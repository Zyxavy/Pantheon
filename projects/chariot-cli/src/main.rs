use std::{
    collections::HashSet,
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    time::{Duration, Instant},
};

const HELP: &str = "chariot skill | status [--compact] | research TERM | research --index | research --semantic QUESTION [--json] | research --keywords TERMS [--json] | research --stop-embed | find TERM [DIR] | screen PROMPT [IMAGE] | voice FILE [--accurate] | voice --record [SEC] [--accurate] | ocr FILE [--pages START[-END]] | review [staged|working|branch] | logcat [--file LOG] [--filter TAG] [--no-ai] | diagnose FILE | init | list | new [project:]NAME | run NAME [--no-ai] | show [ID] | explain ID";

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    ".venv",
    "__pycache__",
];

fn find_json_field<'a>(src: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let mut pos = 0;
    while let Some(found) = src[pos..].find(&needle) {
        let after_key = pos + found + needle.len();
        let rest = src[after_key..].trim_start();
        if let Some(after_colon) = rest.strip_prefix(':') {
            return Some(after_colon.trim_start());
        }
        pos = after_key;
    }
    None
}

fn extract_json_u64(src: &str, key: &str) -> Option<u64> {
    let rest = find_json_field(src, key)?;
    let trimmed = if let Some(inner) = rest.strip_prefix('"') {
        inner.split('"').next()?
    } else {
        rest
    };
    let digits: String = trimmed
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u64>().ok()
    }
}

#[cfg(windows)]
mod proc_check {
    use std::ffi::c_void;

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const STILL_ACTIVE: u32 = 259;

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(desired_access: u32, inherit_handle: i32, process_id: u32) -> *mut c_void;
        fn GetExitCodeProcess(process: *mut c_void, exit_code: *mut u32) -> i32;
        fn GetProcessTimes(
            process: *mut c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
        fn CloseHandle(object: *mut c_void) -> i32;
    }

    struct HandleGuard(*mut c_void);
    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }

    pub fn is_alive(pid: u32, expected_started: Option<u64>) -> bool {
        if pid == 0 {
            return false;
        }
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return false;
        }
        let _guard = HandleGuard(handle);
        let mut exit_code: u32 = 0;
        if unsafe { GetExitCodeProcess(handle, &mut exit_code) } == 0 || exit_code != STILL_ACTIVE {
            return false;
        }
        if let Some(expected) = expected_started {
            let mut creation = FileTime::default();
            let mut exit = FileTime::default();
            let mut kernel = FileTime::default();
            let mut user = FileTime::default();
            if unsafe {
                GetProcessTimes(handle, &mut creation, &mut exit, &mut kernel, &mut user)
            } == 0
            {
                return false;
            }
            let actual = ((creation.high as u64) << 32) | (creation.low as u64);
            if actual != expected {
                return false;
            }
        }
        true
    }
}

#[cfg(not(windows))]
mod proc_check {
    use std::path::Path;

    pub fn is_alive(pid: u32, _expected_started: Option<u64>) -> bool {
        pid > 0 && Path::new(&format!("/proc/{pid}")).exists()
    }
}

fn resolve_model_root() -> Result<PathBuf, String> {
    if let Ok(val) = env::var("CHARIOT_MODEL_ROOT") {
        let trimmed = val.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }
    let exe = env::current_exe().map_err(|_| "Cannot determine executable path.")?;
    exe.parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| "Install under the private model directory before running.".to_string())
}

fn read_service_state(state_dir: &Path, file: &str, pid_key: &str) -> (bool, Option<u32>) {
    let full = state_dir.join(file);
    let Ok(raw) = fs::read_to_string(&full) else {
        return (false, None);
    };
    let clean = raw.trim_start_matches('\u{feff}');
    let Some(pid_u64) = extract_json_u64(clean, pid_key) else {
        return (false, None);
    };
    let Ok(pid) = u32::try_from(pid_u64) else {
        return (false, None);
    };
    let started = extract_json_u64(clean, "started");
    (proc_check::is_alive(pid, started), Some(pid))
}

fn format_status(state_dir: &Path, compact: bool) -> String {
    let services = [
        ("circe", read_service_state(state_dir, "circe-process.json", "id")),
        (
            "phaethon",
            read_service_state(state_dir, "phaethon-process.json", "id"),
        ),
        (
            "embed",
            read_service_state(state_dir, "chariot-embed.json", "pid"),
        ),
    ];
    if compact {
        let active: Vec<&str> = services
            .iter()
            .filter_map(|(name, (alive, _))| alive.then_some(*name))
            .collect();
        if active.is_empty() {
            "AI: off".to_string()
        } else {
            format!("AI: {}", active.join("+"))
        }
    } else {
        services
            .iter()
            .map(|(name, (alive, pid))| {
                if *alive && let Some(p) = pid {
                    format!("{name}: on (PID {p})")
                } else {
                    format!("{name}: off")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn cmd_status(root: &Path, args: &[String]) -> Result<(), String> {
    let compact = match args {
        [] => false,
        [flag] if flag == "--compact" => true,
        _ => return Err(HELP.to_string()),
    };
    let state_dir = root.join("state");
    if !state_dir.is_dir() {
        return Err("Install under the private model directory before running.".to_string());
    }
    println!("{}", format_status(&state_dir, compact));
    Ok(())
}

fn validate_find_term(term: &str) -> Result<String, String> {
    let clean = term.trim();
    const BAD: &[char] = &['\\', '/', '*', '?', '<', '>', '"', '|', '!', ';', ':', '^'];
    if clean.is_empty()
        || clean.len() > 120
        || clean.starts_with('-')
        || clean.contains("..")
        || clean.chars().any(|c| BAD.contains(&c) || c.is_control())
    {
        return Err(
            "Invalid search term. Use a plain filename fragment without path or operator characters."
                .to_string(),
        );
    }
    Ok(clean.to_string())
}

fn walk_find(base: &Path, needle_lower: &str, deadline: Instant) -> (Vec<String>, bool, bool) {
    let mut stack = vec![base.to_path_buf()];
    let mut matches = Vec::new();
    let mut truncated = false;
    let mut timed_out = false;

    while let Some(current) = stack.pop() {
        if Instant::now() > deadline {
            timed_out = true;
            break;
        }
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        for item in entries.flatten() {
            let Ok(ft) = item.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            let name = item.file_name();
            let name_str = name.to_string_lossy();
            if ft.is_dir() {
                if !SKIP_DIRS.contains(&name_str.as_ref()) {
                    stack.push(item.path());
                }
            } else if name_str.to_lowercase().contains(needle_lower) {
                matches.push(item.path().to_string_lossy().into_owned());
                if matches.len() >= 20 {
                    truncated = true;
                    break;
                }
            }
        }
        if truncated {
            break;
        }
    }
    (matches, truncated, timed_out)
}

fn cmd_find(root: &Path, args: &[String]) -> Result<(), String> {
    let (term, dir_opt) = match args {
        [t] => (t.as_str(), None),
        [t, d] => (t.as_str(), Some(d.as_str())),
        _ => return Err(HELP.to_string()),
    };
    let clean = validate_find_term(term)?;
    let search_dir = if let Some(d) = dir_opt {
        let resolved = fs::canonicalize(d).map_err(|_| "Search directory does not exist.")?;
        if !resolved.is_dir() {
            return Err("Search directory does not exist.".to_string());
        }
        Some(resolved)
    } else {
        None
    };

    let es_exe = root.join("tools").join("es").join("es.exe");
    if es_exe.is_file() {
        let mut cmd = Command::new(&es_exe);
        cmd.args(["-n", "20", "-sort", "name"]);
        if let Some(dir) = &search_dir {
            let raw = dir.to_string_lossy();
            let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
            cmd.args(["-path", stripped]);
        }
        cmd.arg(&clean);
        cmd.stdin(Stdio::null());
        if let Ok(output) = cmd.output()
            && output.status.success()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            let lines: Vec<&str> = text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect();
            println!(
                "{}",
                if lines.is_empty() {
                    "No matches.".to_string()
                } else {
                    lines.join("\n")
                }
            );
            return Ok(());
        }
        eprintln!("Warning: Everything CLI unavailable; falling back to directory walk.");
    }

    let base = match search_dir {
        Some(d) => d,
        None => env::current_dir().map_err(|_| "Cannot resolve current directory.")?,
    };
    let (matches, truncated, timed_out) =
        walk_find(&base, &clean.to_lowercase(), Instant::now() + Duration::from_secs(10));
    println!(
        "{}",
        if matches.is_empty() {
            "No matches.".to_string()
        } else {
            matches.join("\n")
        }
    );
    if truncated {
        println!("Warning: Stopped at 20 matches. Narrow the term or directory.");
    }
    if timed_out {
        println!("Warning: Directory walk reached the 10-second limit.");
    }
    Ok(())
}

fn strip_vt(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if matches!(chars.peek(), Some('[')) {
                chars.next();
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn strip_logcat_timestamp(line: &str) -> &str {
    // Format: MM-DD HH:MM:SS.mmm  PID  TID <rest>
    let bytes = line.as_bytes();
    if bytes.len() < 19
        || !bytes[0].is_ascii_digit()
        || !bytes[1].is_ascii_digit()
        || bytes[2] != b'-'
        || !bytes[3].is_ascii_digit()
        || !bytes[4].is_ascii_digit()
        || bytes[5] != b' '
    {
        return line;
    }
    let mut i = 6;
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    // HH:MM:SS.mmm
    let time_start = i;
    while i < bytes.len() && (bytes[i].is_ascii_digit() || matches!(bytes[i], b':' | b'.')) {
        i += 1;
    }
    if i == time_start || i >= bytes.len() || bytes[i] != b' ' {
        return line;
    }
    // Skip two integer fields (PID, TID)
    for _ in 0..2 {
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        let d0 = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == d0 || i >= bytes.len() || bytes[i] != b' ' {
            return line;
        }
    }
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    &line[i..]
}

fn matches_default_logcat(line: &str) -> bool {
    const MARKERS: &[&str] = &[
        "FATAL EXCEPTION",
        "AndroidRuntime",
        "Exception",
        "Error",
        "ANR in",
        "E/",
        "F/",
        "Caused by:",
    ];
    if MARKERS.iter().any(|m| line.contains(m)) {
        return true;
    }
    let trimmed_start = line.trim_start();
    trimmed_start.len() < line.len() && trimmed_start.starts_with("at ")
}

fn filter_logcat(raw: &str, tag: Option<&str>) -> (usize, Vec<String>) {
    let cleaned = strip_vt(raw);
    let lines: Vec<&str> = cleaned.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let total = lines.len();
    let tag_lower = tag.map(str::to_lowercase);
    let mut seen = HashSet::new();
    let mut kept = Vec::new();

    for line in lines {
        let clean = line.trim_end();
        if clean.is_empty() {
            continue;
        }
        let matched = match &tag_lower {
            Some(needle) => clean.to_lowercase().contains(needle),
            None => matches_default_logcat(clean),
        };
        if !matched {
            continue;
        }
        let norm = strip_logcat_timestamp(clean).to_string();
        if !seen.insert(norm) {
            continue;
        }
        let truncated: String = clean.chars().take(220).collect();
        kept.push(truncated);
        if kept.len() >= 45 {
            break;
        }
    }
    (total, kept)
}

fn cmd_logcat(args: &[String]) -> Result<(), String> {
    let mut file: Option<&str> = None;
    let mut tag: Option<&str> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--file" if i + 1 < args.len() => {
                file = Some(&args[i + 1]);
                i += 2;
            }
            "--filter" if i + 1 < args.len() => {
                tag = Some(&args[i + 1]);
                i += 2;
            }
            "--no-ai" => {
                i += 1;
            }
            _ => return Err("Use chariot logcat [--file LOG] [--filter TAG] [--no-ai].".to_string()),
        }
    }

    let raw = if let Some(path) = file {
        let meta = fs::metadata(path).map_err(|_| "Logcat file not found.")?;
        if !meta.is_file() {
            return Err("Logcat file not found.".to_string());
        }
        fs::read_to_string(path).map_err(|_| "Cannot read logcat file.")?
    } else {
        let devs = Command::new("adb")
            .arg("devices")
            .stdin(Stdio::null())
            .output()
            .map_err(|_| "ADB unavailable. Connect an authorized device or pass --file LOG.")?;
        if !devs.status.success() {
            return Err("ADB unavailable. Connect an authorized device or pass --file LOG.".to_string());
        }
        let stdout = String::from_utf8_lossy(&devs.stdout);
        let online = stdout
            .lines()
            .skip(1)
            .map(str::trim)
            .filter(|l| l.ends_with("\tdevice"))
            .count();
        if online != 1 {
            return Err(format!(
                "Expected 1 authorized ADB device, found {online}. Connect one device or pass --file LOG."
            ));
        }
        let cap = Command::new("adb")
            .args(["logcat", "-d", "-t", "400", "-v", "brief", "*:W"])
            .stdin(Stdio::null())
            .output()
            .map_err(|_| "Failed to read logcat from ADB.")?;
        if !cap.status.success() {
            return Err("Failed to read logcat from ADB.".to_string());
        }
        String::from_utf8_lossy(&cap.stdout).into_owned()
    };

    let (total, kept) = filter_logcat(&raw, tag);
    println!("Logcat filtered: {} unique error lines from {total} lines.", kept.len());
    if kept.is_empty() {
        println!("No matching crash or error lines found.");
    } else {
        for line in kept {
            println!("{line}");
        }
    }
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    let Some((action, rest)) = args.split_first() else {
        println!("{HELP}");
        return Ok(());
    };
    if action == "--help" {
        println!("{HELP}");
        return Ok(());
    }
    let root = resolve_model_root()?;
    match action.as_str() {
        "status" => cmd_status(&root, rest),
        "find" => cmd_find(&root, rest),
        "logcat" => cmd_logcat(rest),
        _ => Err(HELP.to_string()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_find_terms() {
        assert_eq!(
            validate_find_term("  helios-tools.mjs  ").unwrap(),
            "helios-tools.mjs"
        );
        for bad in [
            "",
            "   ",
            "-flag",
            "../secret",
            "a/b",
            "a\\b",
            "*.txt",
            "a|b",
            "a;b",
        ] {
            assert!(validate_find_term(bad).is_err(), "expected err for {bad:?}");
        }
    }

    #[test]
    fn strips_vt_and_filters_deduplicates_logcat() {
        let sample = [
            "12-23 14:10:01.100 100 100 D ActivityThread: noise",
            "\x1b[31m12-23 14:10:01.200 100 100 E AndroidRuntime: FATAL EXCEPTION: main\x1b[0m",
            "12-23 14:10:01.201 100 100 E AndroidRuntime:     at com.demo.App.run(App.kt:12)",
            "12-23 14:10:01.205 100 100 E AndroidRuntime:     at com.demo.App.run(App.kt:12)",
            "12-23 14:10:01.300 100 100 I Choreographer: Skipped 2 frames",
        ]
        .join("\n");
        let (total, kept) = filter_logcat(&sample, None);
        assert_eq!(total, 5);
        assert_eq!(kept.len(), 2);
        assert!(kept[0].contains("FATAL EXCEPTION"));
        assert!(kept[1].contains("App.kt:12"));

        let (_, tagged) = filter_logcat(&sample, Some("Choreographer"));
        assert_eq!(tagged.len(), 1);
        assert!(tagged[0].contains("Skipped 2 frames"));
    }

    #[test]
    fn status_reads_active_and_inactive_services() {
        let tmp = env::temp_dir().join(format!("chariot-cli-status-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        assert_eq!(format_status(&tmp, true), "AI: off");

        fs::write(
            tmp.join("circe-process.json"),
            format!(r#"{{"id": {}}}"#, std::process::id()),
        )
        .unwrap();
        fs::write(
            tmp.join("chariot-embed.json"),
            format!(r#"{{"pid": {}, "port": 18090}}"#, std::process::id()),
        )
        .unwrap();
        assert_eq!(format_status(&tmp, true), "AI: circe+embed");
        let full = format_status(&tmp, false);
        assert!(full.contains("circe: on (PID"));
        assert!(full.contains("phaethon: off"));
        assert!(full.contains("embed: on (PID"));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn find_walks_directory_and_skips_ignored_dirs() {
        let tmp = env::temp_dir().join(format!("chariot-cli-find-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("src")).unwrap();
        fs::create_dir_all(tmp.join("node_modules")).unwrap();
        fs::write(tmp.join("src/helios-tools.mjs"), "").unwrap();
        fs::write(tmp.join("node_modules/helios-tools.mjs"), "").unwrap();

        let (matches, truncated, timed_out) =
            walk_find(&tmp, "helios-tools", Instant::now() + Duration::from_secs(5));
        assert!(!truncated && !timed_out);
        assert_eq!(matches.len(), 1);
        assert!(matches[0].ends_with("helios-tools.mjs"));
        assert!(!matches[0].contains("node_modules"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
