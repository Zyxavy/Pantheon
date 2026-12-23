use rmcp::{Json, ServiceExt, handler::server::wrapper::Parameters, schemars, tool, tool_router};
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    process::Stdio,
    time::{Duration, Instant},
};
use tokio::process::Command;
use walkdir::WalkDir;

#[derive(Clone, Copy, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Scope {
    Device,
    Windows,
    Wsl,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Search {
    /// Copy the literal filename or fragment. Never append a filter or a ranking topic.
    query: String,
    /// Always specify windows for Windows or Downloads, wsl for Debian, device for both.
    scope: Scope,
    /// Only a separately requested file type, without a dot.
    extension: Option<String>,
    #[serde(default)]
    exact: bool,
    limit: Option<usize>,
    /// Only true when the user explicitly requests full paths. Defaults to filenames.
    #[serde(default)]
    include_paths: bool,
    /// Semantic topic only. Omit for ordinary or exact searches. Never copy query here.
    rank_by: Option<String>,
}

#[derive(Default, Serialize, schemars::JsonSchema)]
struct Matches {
    paths: Vec<String>,
    returned_count: usize,
    truncated: bool,
    incomplete: bool,
    display: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
}

impl Search {
    fn validate(&mut self) -> Result<(), String> {
        if let Some(topic) = &self.rank_by
            && (self.exact
                || topic.trim().is_empty()
                || topic.len() > 256
                || topic.chars().any(char::is_control))
        {
            return Err("Ranking needs a short topic and a partial name.".into());
        }
        self.query = self.query.trim().to_lowercase();
        if self.query.is_empty()
            || self.query.len() > 512
            || self.query.contains("..")
            || self.query.starts_with('-')
            || !self
                .query
                .chars()
                .all(|c| c.is_alphanumeric() || " _-.()".contains(c))
        {
            return Err("Use a literal filename or substring without paths or operators.".into());
        }
        if let Some(ext) = &mut self.extension {
            *ext = ext.strip_prefix('.').unwrap_or(ext).to_ascii_lowercase();
            if ext.is_empty() || ext.len() > 16 || !ext.bytes().all(|c| c.is_ascii_alphanumeric()) {
                return Err("Use a simple extension such as pdf.".into());
            }
        }
        if !(1..=20).contains(&self.limit.unwrap_or(20)) {
            return Err("Limit must be between 1 and 20.".into());
        }
        Ok(())
    }

    fn matches(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        (if self.exact {
            name == self.query
        } else {
            name.contains(&self.query)
        }) && self
            .extension
            .as_ref()
            .is_none_or(|ext| name.ends_with(&format!(".{ext}")))
    }

    fn pattern(&self) -> String {
        // Validation excludes every regex metacharacter except these three.
        let literal = self
            .query
            .replace('.', r"\.")
            .replace('(', r"\(")
            .replace(')', r"\)");
        if self.exact {
            return format!("^{literal}$");
        }
        match &self.extension {
            Some(ext) => format!(r"^(?=.*{literal}).*\.{ext}$"),
            None => format!("(?:{literal})"),
        }
    }
}

fn basename(path: &str) -> &str {
    let separator = if path.starts_with('/') { '/' } else { '\\' };
    path.rsplit(separator).next().unwrap_or(path)
}

impl Matches {
    fn warn(&mut self, text: &str) {
        self.display.push('\n');
        self.display.push_str(text);
        self.warnings.push(text.to_owned());
    }

    fn finish(mut self, limit: usize, include_paths: bool) -> Self {
        self.truncated = self.paths.len() > limit;
        self.paths.truncate(limit);
        self.returned_count = self.paths.len();
        if !include_paths {
            for path in &mut self.paths {
                *path = basename(path).to_owned();
            }
        }
        self.display = self.paths.join("\n");
        if self.paths.is_empty() {
            self.display = "No matches in searched locations.".into();
        }
        if self.truncated {
            self.warn("More matches available.");
        }
        if self.incomplete {
            self.warn("Search incomplete.");
        }
        self
    }
}

async fn windows(search: &Search, found: &mut Matches) -> Result<(), String> {
    let root = std::env::var("PAN_WINDOWS_DIR").map_err(|_| "Missing PAN_WINDOWS_DIR")?;
    let root = Path::new(&root);
    let file = tempfile::Builder::new()
        .suffix(".txt")
        .tempfile_in(root.join("private"))
        .map_err(|_| "Cannot create private Everything export")?
        .into_temp_path();
    let dest = Command::new("wslpath")
        .arg("-w")
        .arg(file.as_os_str())
        .output()
        .await
        .map_err(|_| "WSL path conversion failed")?;
    if !dest.status.success() {
        return Err("Invalid export location".into());
    }
    let path = String::from_utf8(dest.stdout).map_err(|_| "Invalid export path")?;
    let mut cmd = Command::new(root.join("tools/es/es.exe"));
    cmd.kill_on_drop(true)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .args([
            "-timeout",
            "4000",
            "-n",
            "101",
            "/a-d",
            "-utf8-bom",
            "-export-txt",
            path.trim(),
            "-regex",
            &search.pattern(),
        ]);
    let status = tokio::time::timeout(Duration::from_secs(10), cmd.status())
        .await
        .map_err(|_| "Everything timed out")?
        .map_err(|_| "Cannot start ES")?;
    if !status.success() {
        return Err("Everything unavailable".into());
    }
    let data = std::fs::read_to_string(&file).map_err(|_| "Cannot read Everything export")?;
    for (i, line) in data.trim_start_matches('\u{feff}').lines().enumerate() {
        if i == 100 {
            found.incomplete = true;
            break;
        }
        // Only return local drive paths. Never open a file from the index.
        if !line.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            || line.get(1..3) != Some(":\\")
            || line[3..].contains([':', '/'])
            || line.split('\\').any(|s| matches!(s, "" | "." | ".."))
            || line.chars().any(char::is_control)
        {
            continue;
        }
        if search.matches(line.rsplit('\\').next().unwrap_or_default()) {
            found.paths.push(line.to_owned());
        }
    }
    Ok(())
}

fn linux(search: &Search, found: &mut Matches) {
    let start = Instant::now();
    use std::os::unix::fs::MetadataExt;
    let (Ok(root), Ok(entries)) = (std::fs::metadata("/"), std::fs::read_dir("/")) else {
        found.incomplete = true;
        return;
    };
    // Filter mounts before walking. Skipping an unentered mount with
    // WalkDir::filter_entry can discard its parent's remaining entries.
    // Walk /home first so user files are found before large system trees.
    let mut trees: Vec<_> = entries
        .flatten()
        .filter(|e| {
            !matches!(e.file_name().to_str(), Some("proc" | "sys" | "dev" | "run"))
                && e.metadata()
                    .is_ok_and(|m| m.dev() == root.dev() && !m.is_symlink())
        })
        .collect();
    trees.sort_by_key(|e| match e.file_name().to_str() {
        Some("home") => 0,
        Some("root") => 1,
        _ => 2,
    });
    for item in trees.into_iter().flat_map(|e| {
        WalkDir::new(e.path())
            .same_file_system(true)
            .follow_root_links(false)
    }) {
        if start.elapsed() > Duration::from_secs(9) {
            found.incomplete = true;
            break;
        }
        let Ok(entry) = item else { continue };
        if !entry.file_type().is_file() {
            continue;
        }
        if let Some(path) = entry.path().to_str()
            && !path.chars().any(char::is_control)
            && entry
                .file_name()
                .to_str()
                .is_some_and(|n| search.matches(n))
        {
            found.paths.push(path.to_owned());
            if found.paths.len() > search.limit.unwrap_or(20) {
                break;
            }
        }
    }
}

async fn rank_with_aethalides(topic: &str, paths: &mut [String]) -> Result<(), ()> {
    use tokio::io::AsyncWriteExt;
    let root = std::env::var_os("PAN_WINDOWS_DIR").ok_or(())?;
    let dir = Path::new(&root).join("Aethalides");
    let names: Vec<_> = paths.iter().map(|p| basename(p)).collect();
    let input = serde_json::to_vec(&(topic, names)).map_err(|_| ())?;
    let output = tokio::time::timeout(Duration::from_secs(15), async {
        let mut child = Command::new(dir.join("env/Scripts/python.exe"))
            .current_dir(&dir)
            .args(["-I", "-B", "aethalides.py"])
            .kill_on_drop(true)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        child.stdin.take().unwrap().write_all(&input).await?;
        child.wait_with_output().await
    })
    .await
    .map_err(|_| ())?
    .map_err(|_| ())?;
    if !output.status.success() {
        return Err(());
    }
    let order: Vec<usize> = serde_json::from_slice(&output.stdout).map_err(|_| ())?;
    let mut check = order.clone();
    check.sort_unstable();
    if !check.into_iter().eq(0..paths.len()) {
        return Err(());
    }
    let original = paths.to_vec();
    for (path, index) in paths.iter_mut().zip(order) {
        path.clone_from(&original[index]);
    }
    Ok(())
}

#[derive(Clone)]
struct Pan;

#[tool_router(server_handler)]
impl Pan {
    #[tool(
        description = "Find filenames. Always include scope and query. For semantic ranking of names containing X by topic Y, use query X and rank_by Y. For an exact filename include its suffix and set exact true."
    )]
    async fn everything_search(
        &self,
        Parameters(mut search): Parameters<Search>,
    ) -> Result<Json<Matches>, String> {
        search.validate()?;
        let limit = search.limit.unwrap_or(20);
        let include_paths = search.include_paths;
        let topic = search.rank_by.take();
        if topic.is_some() {
            search.limit = Some(20);
        }
        let mut found = Matches::default();
        if !matches!(search.scope, Scope::Wsl) {
            windows(&search, &mut found).await?;
        }
        if !matches!(search.scope, Scope::Windows) && found.paths.len() <= limit {
            found = tokio::task::spawn_blocking(move || {
                linux(&search, &mut found);
                found
            })
            .await
            .map_err(|_| "WSL search failed")?;
        }
        if let Some(topic) = topic
            && found.paths.len() > 1
        {
            let n = found.paths.len().min(20);
            if rank_with_aethalides(&topic, &mut found.paths[..n])
                .await
                .is_err()
            {
                let mut result = found.finish(limit, include_paths);
                result.warn("Aethalides NPU ranking unavailable. Original order retained.");
                return Ok(Json(result));
            }
        }
        Ok(Json(found.finish(limit, include_paths)))
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    Pan.serve(rmcp::transport::stdio()).await?.waiting().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn search(query: &str) -> Search {
        Search {
            query: query.into(),
            scope: Scope::Device,
            exact: false,
            extension: None,
            limit: None,
            include_paths: false,
            rank_by: None,
        }
    }

    #[test]
    fn require_scope_and_separate_ranking() {
        assert!(serde_json::from_str::<Search>(r#"{"query":"report"}"#).is_err());
        for scope in ["windows", "wsl", "device"] {
            let mut s: Search = serde_json::from_value(serde_json::json!({
                "query":"Report", "scope":scope, "rank_by":"vehicle maintenance"
            }))
            .unwrap();
            s.validate().unwrap();
            assert_eq!(s.query, "report");
            assert_eq!(s.rank_by.as_deref(), Some("vehicle maintenance"));
            s.exact = true;
            assert!(s.validate().is_err());
        }
    }

    #[test]
    fn reject_expressions_and_invalid_limits() {
        for q in ["", "-export", "../secret", "a|b", "regex:x", "a*", "x\ny"] {
            assert!(search(q).validate().is_err());
        }
        let mut s = search("pan");
        s.limit = Some(21);
        assert!(s.validate().is_err());
        s.limit = None;
        s.extension = Some("pdf|exe".into());
        assert!(s.validate().is_err());
    }

    #[test]
    fn exact_and_extension() {
        let mut s = search("REPORT (预算).pdf");
        s.exact = true;
        s.validate().unwrap();
        assert_eq!(s.pattern(), r"^report \(预算\)\.pdf$");
        assert!(s.matches("Report (预算).PDF"));
        assert!(!s.matches("Report (预算).pdf.txt"));
        s.exact = false;
        s.extension = Some("txt".into());
        assert!(s.matches("Report (预算).pdf.txt"));
        assert!(!s.matches("Report (预算).pdf"));
    }

    #[test]
    fn names_preserve_duplicates_unicode_and_suffixes() {
        let paths = vec![
            r"C:\example\预算 v2.pdf.txt".to_string(),
            "/tmp/预算 v2.pdf.txt".into(),
            r"/tmp/a\b".into(),
        ];
        let names = Matches {
            paths: paths.clone(),
            ..Default::default()
        }
        .finish(20, false);
        assert_eq!(names.paths, ["预算 v2.pdf.txt", "预算 v2.pdf.txt", r"a\b"]);
        assert_eq!(names.returned_count, 3);
        assert!(!names.display.contains("example"));
        let full = Matches {
            paths: paths.clone(),
            ..Default::default()
        }
        .finish(20, true);
        assert_eq!(full.paths, paths);
    }

    #[test]
    fn incomplete_empty_search_is_qualified() {
        let result = Matches {
            incomplete: true,
            ..Default::default()
        }
        .finish(20, false);
        assert_eq!(result.returned_count, 0);
        assert_eq!(result.warnings, ["Search incomplete."]);
        assert_eq!(
            result.display,
            "No matches in searched locations.\nSearch incomplete."
        );
    }

    #[test]
    fn bounded_display() {
        let data = Matches {
            paths: vec!["first".into(), "second".into()],
            ..Default::default()
        }
        .finish(1, false);
        assert!(data.truncated);
        assert_eq!(data.warnings, ["More matches available."]);
        assert_eq!(data.display, "first\nMore matches available.");
    }
}
