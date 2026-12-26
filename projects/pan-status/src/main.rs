use std::{env, fs, path::PathBuf, process::ExitCode};

const PORT: u16 = 18080;

#[derive(Debug, PartialEq, Eq)]
struct PanState {
    id: u32,
    started: Option<u64>,
    address: Option<String>,
}

fn unescape_json_string(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('/') => out.push('/'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => break,
            }
        } else {
            out.push(c);
        }
    }
    out
}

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

fn extract_json_string(src: &str, key: &str) -> Option<String> {
    let rest = find_json_field(src, key)?.strip_prefix('"')?;
    let mut escaped = false;
    for (idx, ch) in rest.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(unescape_json_string(&rest[..idx]));
        }
    }
    None
}

fn extract_json_u64(src: &str, key: &str) -> Option<u64> {
    let rest = find_json_field(src, key)?;
    if rest.starts_with('"') {
        return extract_json_string(src, key)?.trim().parse::<u64>().ok();
    }
    let digits: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u64>().ok()
    }
}

fn parse_state(raw: &str) -> Option<PanState> {
    let clean = raw.trim_start_matches('\u{feff}');
    let id = u32::try_from(extract_json_u64(clean, "id")?).ok()?;
    if id == 0 {
        return None;
    }
    let started = extract_json_u64(clean, "started");
    let address = extract_json_string(clean, "address").filter(|s| !s.trim().is_empty());
    Some(PanState {
        id,
        started,
        address,
    })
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

fn state_file_path() -> Option<PathBuf> {
    if let Ok(override_path) = env::var("PAN_STATE_FILE") {
        let trimmed = override_path.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    let local = env::var_os("LOCALAPPDATA")?;
    Some(
        PathBuf::from(local)
            .join("Pan")
            .join("private")
            .join("server.json"),
    )
}

fn format_status(state: Option<&PanState>, alive: bool, compact: bool) -> String {
    if compact {
        return if alive { "Pan: on" } else { "Pan: off" }.to_string();
    }
    if alive && let Some(s) = state {
        let addr = s.address.as_deref().unwrap_or("127.0.0.1");
        format!("Pan is on (PID {}, {addr}:{PORT}).", s.id)
    } else {
        "Pan is off.".to_string()
    }
}

fn check_status(path: Option<PathBuf>, compact: bool) -> String {
    let state = path
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|raw| parse_state(&raw));
    let alive = state
        .as_ref()
        .is_some_and(|s| proc_check::is_alive(s.id, s.started));
    format_status(state.as_ref(), alive, compact)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let compact = match args.as_slice() {
        [] => false,
        [flag] if flag == "--compact" || flag == "-c" => true,
        [flag] if flag == "--help" || flag == "-h" => {
            println!("Usage: pan-status [--compact]");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("Usage: pan-status [--compact]");
            return ExitCode::from(2);
        }
    };
    println!("{}", check_status(state_file_path(), compact));
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_powershell_json_with_bom() {
        let raw = "\u{feff}{\r\n    \"id\":  4242,\r\n    \"started\":  \"134112345678900000\",\r\n    \"address\":  \"172.24.0.1\",\r\n    \"command\":  \"C:\\\\Pan\\\\llama-server.exe --port 18080\"\r\n}\r\n";
        let state = parse_state(raw).unwrap();
        assert_eq!(
            state,
            PanState {
                id: 4242,
                started: Some(134_112_345_678_900_000),
                address: Some("172.24.0.1".into()),
            }
        );
    }

    #[test]
    fn rejects_malformed_or_zero_id() {
        assert!(parse_state("{}").is_none());
        assert!(parse_state(r#"{"id": 0}"#).is_none());
        assert!(parse_state("not json").is_none());
    }

    #[test]
    fn formats_compact_and_verbose_output() {
        let state = PanState {
            id: 9001,
            started: None,
            address: Some("172.24.0.1".into()),
        };
        assert_eq!(format_status(Some(&state), true, true), "Pan: on");
        assert_eq!(format_status(Some(&state), false, true), "Pan: off");
        assert_eq!(
            format_status(Some(&state), true, false),
            "Pan is on (PID 9001, 172.24.0.1:18080)."
        );
        assert_eq!(format_status(None, false, false), "Pan is off.");
    }

    #[test]
    fn detects_live_and_dead_pid_from_state_file() {
        let tmp = env::temp_dir().join(format!("pan-status-test-{}.json", std::process::id()));
        fs::write(
            &tmp,
            format!(r#"{{"id": {}, "address": "127.0.0.1"}}"#, std::process::id()),
        )
        .unwrap();
        assert_eq!(check_status(Some(tmp.clone()), true), "Pan: on");
        fs::write(&tmp, r#"{"id": 99999999, "address": "127.0.0.1"}"#).unwrap();
        assert_eq!(check_status(Some(tmp.clone()), true), "Pan: off");
        let _ = fs::remove_file(&tmp);
    }
}
