use rmcp::{Json, ServiceExt, handler::server::wrapper::Parameters, schemars, tool, tool_router};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::Mutex,
};
use walkdir::WalkDir;

const AETHALIDES_IDLE_SECS: u64 = 180;
const AETHALIDES_REFRESH_MARGIN_SECS: u64 = 10;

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

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct DiskUsageRequest {
    /// Directory path to inspect (WSL path such as /home/user or Windows drive path such as C:\Users).
    path: String,
    /// Maximum number of top entries to return (1 to 30, default 15).
    limit: Option<usize>,
}

#[derive(Debug, Serialize, PartialEq, schemars::JsonSchema)]
struct DiskEntry {
    name: String,
    bytes: u64,
    size: String,
    is_dir: bool,
}

#[derive(Serialize, schemars::JsonSchema)]
struct DiskUsageResult {
    entries: Vec<DiskEntry>,
    total_bytes: u64,
    total_size: String,
    incomplete: bool,
    display: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct SemanticRankRequest {
    /// Short semantic query to rank candidates against (1 to 512 chars).
    query: String,
    /// Candidate snippets, headings, or descriptions to rank on Intel AI Boost NPU (1 to 50 items).
    items: Vec<String>,
    /// Maximum number of top results to return (1 to 50, default 10).
    limit: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize, schemars::JsonSchema)]
struct RankedItem {
    index: usize,
    score: f64,
    text: String,
}

#[derive(Serialize, schemars::JsonSchema)]
struct SemanticRankResult {
    results: Vec<RankedItem>,
    worker_ms: f64,
    display: String,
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

impl DiskUsageRequest {
    fn validate(&mut self) -> Result<usize, String> {
        self.path = self.path.trim().to_string();
        if self.path.is_empty()
            || self.path.len() > 512
            || self.path.contains("..")
            || self.path.chars().any(char::is_control)
        {
            return Err("Supply a valid absolute WSL or Windows directory path.".into());
        }
        let is_wsl = self.path.starts_with('/');
        let is_win = self
            .path
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
            && self.path.get(1..3) == Some(":\\");
        if !is_wsl && !is_win {
            return Err("Path must be an absolute WSL path (/...) or Windows drive path (C:\\...).".into());
        }
        let limit = self.limit.unwrap_or(15);
        if !(1..=30).contains(&limit) {
            return Err("Limit must be between 1 and 30.".into());
        }
        Ok(limit)
    }
}

impl SemanticRankRequest {
    fn validate(&mut self) -> Result<usize, String> {
        self.query = self.query.trim().to_string();
        if self.query.is_empty()
            || self.query.len() > 512
            || self.query.chars().any(char::is_control)
        {
            return Err("Query must be 1 to 512 printable characters.".into());
        }
        if self.items.is_empty() || self.items.len() > 50 {
            return Err("Provide between 1 and 50 items to rank.".into());
        }
        for item in &mut self.items {
            let trimmed = item.trim();
            if trimmed.is_empty() || trimmed.len() > 2048 {
                return Err("Each item must be 1 to 2048 characters.".into());
            }
            *item = trimmed.to_string();
        }
        let limit = self.limit.unwrap_or(10).min(self.items.len());
        if !(1..=50).contains(&limit) {
            return Err("Limit must be between 1 and 50.".into());
        }
        Ok(limit)
    }
}

fn basename(path: &str) -> &str {
    let separator = if path.starts_with('/') { '/' } else { '\\' };
    path.rsplit(separator).next().unwrap_or(path)
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut val = bytes as f64;
    for (i, unit) in UNITS.iter().enumerate() {
        if val < 1024.0 || i == UNITS.len() - 1 {
            return if i == 0 {
                format!("{bytes} B")
            } else {
                format!("{val:.1} {unit}")
            };
        }
        val /= 1024.0;
    }
    format!("{bytes} B")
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

fn scan_disk_usage(root: &Path, limit: usize) -> Result<DiskUsageResult, String> {
    let meta = std::fs::symlink_metadata(root)
        .map_err(|_| "Target path does not exist or cannot be accessed.")?;
    if !meta.is_dir() {
        return Err("Target path must be a directory.".into());
    }
    let start = Instant::now();
    let mut incomplete = false;
    let mut entries = Vec::new();
    let mut total_bytes: u64 = 0;

    let read_dir = std::fs::read_dir(root).map_err(|_| "Cannot read target directory.")?;
    for item in read_dir {
        if start.elapsed() > Duration::from_secs(10) {
            incomplete = true;
            break;
        }
        let Ok(entry) = item else {
            incomplete = true;
            continue;
        };
        let Ok(ft) = entry.file_type() else {
            incomplete = true;
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.chars().any(char::is_control) {
            continue;
        }
        let bytes = if ft.is_file() {
            entry.metadata().map(|m| m.len()).unwrap_or(0)
        } else if ft.is_dir() {
            let mut dir_bytes: u64 = 0;
            for sub in WalkDir::new(entry.path())
                .same_file_system(true)
                .follow_links(false)
            {
                if start.elapsed() > Duration::from_secs(10) {
                    incomplete = true;
                    break;
                }
                if let Ok(de) = sub
                    && de.file_type().is_file()
                    && let Ok(m) = de.metadata()
                {
                    dir_bytes = dir_bytes.saturating_add(m.len());
                }
            }
            dir_bytes
        } else {
            continue;
        };
        total_bytes = total_bytes.saturating_add(bytes);
        entries.push(DiskEntry {
            name,
            bytes,
            size: human_size(bytes),
            is_dir: ft.is_dir(),
        });
    }

    entries.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    entries.truncate(limit);
    let total_size = human_size(total_bytes);
    let mut lines: Vec<String> = entries
        .iter()
        .map(|e| {
            let kind = if e.is_dir { "/" } else { "" };
            format!("{:>10}  {}{}", e.size, e.name, kind)
        })
        .collect();
    if lines.is_empty() {
        lines.push("Directory is empty.".into());
    }
    if incomplete {
        lines.push("Scan incomplete (10s budget reached).".into());
    }
    Ok(DiskUsageResult {
        entries,
        total_bytes,
        total_size,
        incomplete,
        display: lines.join("\n"),
    })
}

struct AethalidesWorker {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    last_used: Instant,
}

impl AethalidesWorker {
    fn spawn() -> Result<Self, String> {
        let root = std::env::var_os("PAN_WINDOWS_DIR").ok_or("Missing PAN_WINDOWS_DIR")?;
        let dir = Path::new(&root).join("Aethalides");
        let mut child = Command::new(dir.join("env/Scripts/python.exe"))
            .current_dir(&dir)
            .env("AETHALIDES_IDLE_SECS", AETHALIDES_IDLE_SECS.to_string())
            .args(["-I", "-B", "aethalides.py", "--daemon"])
            .kill_on_drop(true)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "Cannot start Aethalides worker")?;
        let stdin = child.stdin.take().ok_or("Missing worker stdin")?;
        let stdout = BufReader::new(child.stdout.take().ok_or("Missing worker stdout")?);
        Ok(Self {
            child,
            stdin,
            stdout,
            last_used: Instant::now(),
        })
    }

    fn is_stale(&mut self) -> bool {
        if self.last_used.elapsed()
            >= Duration::from_secs(AETHALIDES_IDLE_SECS - AETHALIDES_REFRESH_MARGIN_SECS)
        {
            return true;
        }
        matches!(self.child.try_wait(), Ok(Some(_)) | Err(_))
    }

    async fn exchange(&mut self, request: &serde_json::Value) -> Result<serde_json::Value, String> {
        let mut line = serde_json::to_string(request).map_err(|_| "Serialization failed")?;
        line.push('\n');
        let resp_line = tokio::time::timeout(Duration::from_secs(20), async {
            self.stdin
                .write_all(line.as_bytes())
                .await
                .map_err(|_| "Worker write failed")?;
            self.stdin
                .flush()
                .await
                .map_err(|_| "Worker flush failed")?;
            let mut out = String::new();
            let n = self
                .stdout
                .read_line(&mut out)
                .await
                .map_err(|_| "Worker read failed")?;
            if n == 0 {
                return Err("Worker closed stdout");
            }
            Ok(out)
        })
        .await
        .map_err(|_| "Aethalides worker timed out")?
        .map_err(str::to_string)?;
        self.last_used = Instant::now();
        let val: serde_json::Value =
            serde_json::from_str(resp_line.trim()).map_err(|_| "Invalid worker JSON")?;
        if let Some(err) = val.get("error").and_then(|e| e.as_str()) {
            return Err(err.to_string());
        }
        Ok(val)
    }
}

#[derive(Clone, Default)]
struct Pan {
    aethalides: Arc<Mutex<Option<AethalidesWorker>>>,
}

impl Pan {
    async fn call_aethalides(&self, request: serde_json::Value) -> Result<serde_json::Value, String> {
        let mut guard = self.aethalides.lock().await;
        if let Some(worker) = guard.as_mut()
            && !worker.is_stale()
        {
            match worker.exchange(&request).await {
                Ok(val) => return Ok(val),
                Err(_) => {
                    *guard = None;
                }
            }
        } else {
            *guard = None;
        }
        let mut fresh = AethalidesWorker::spawn()?;
        let res = fresh.exchange(&request).await;
        match res {
            Ok(val) => {
                *guard = Some(fresh);
                Ok(val)
            }
            Err(e) => Err(e),
        }
    }

    async fn rank_with_aethalides(&self, topic: &str, paths: &mut [String]) -> Result<(), ()> {
        let names: Vec<_> = paths.iter().map(|p| basename(p)).collect();
        let resp = self
            .call_aethalides(serde_json::json!({
                "mode": "filenames",
                "topic": topic,
                "names": names,
            }))
            .await
            .map_err(|_| ())?;
        let order: Vec<usize> = serde_json::from_value(
            resp.get("order").cloned().ok_or(())?,
        )
        .map_err(|_| ())?;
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
}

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
            if self
                .rank_with_aethalides(&topic, &mut found.paths[..n])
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

    #[tool(
        description = "Return a bounded top-N disk usage breakdown for an absolute WSL (/...) or Windows (C:\\...) directory without using model tokens."
    )]
    async fn disk_usage(
        &self,
        Parameters(mut req): Parameters<DiskUsageRequest>,
    ) -> Result<Json<DiskUsageResult>, String> {
        let limit = req.validate()?;
        let target: PathBuf = if req.path.starts_with('/') {
            PathBuf::from(&req.path)
        } else {
            let out = Command::new("wslpath")
                .args(["-u", &req.path])
                .output()
                .await
                .map_err(|_| "WSL path conversion failed")?;
            if !out.status.success() {
                return Err("Invalid Windows path".into());
            }
            let converted = String::from_utf8(out.stdout).map_err(|_| "Invalid UTF-8 path")?;
            PathBuf::from(converted.trim())
        };
        let result = tokio::task::spawn_blocking(move || scan_disk_usage(&target, limit))
            .await
            .map_err(|_| "Disk usage scan failed")??;
        Ok(Json(result))
    }

    #[tool(
        description = "Rank 1 to 50 short text snippets, doc headings, or descriptions by semantic similarity to query using the warm Intel AI Boost NPU worker (Aethalides)."
    )]
    async fn semantic_rank(
        &self,
        Parameters(mut req): Parameters<SemanticRankRequest>,
    ) -> Result<Json<SemanticRankResult>, String> {
        let limit = req.validate()?;
        let resp = self
            .call_aethalides(serde_json::json!({
                "mode": "texts",
                "query": req.query,
                "items": req.items,
            }))
            .await
            .map_err(|e| format!("Aethalides NPU ranking failed: {e}"))?;
        let worker_ms = resp
            .get("worker_ms")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        let raw = resp
            .get("ranked")
            .and_then(|v| v.as_array())
            .ok_or("Missing ranked array from Aethalides")?;
        let mut results = Vec::with_capacity(limit);
        for entry in raw.iter().take(limit) {
            let index = entry
                .get("index")
                .and_then(|v| v.as_u64())
                .ok_or("Invalid index from Aethalides")? as usize;
            let score = entry
                .get("score")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            let Some(text) = req.items.get(index) else {
                return Err("Out-of-range index from Aethalides".into());
            };
            results.push(RankedItem {
                index,
                score,
                text: text.clone(),
            });
        }
        let display = results
            .iter()
            .map(|r| format!("[{}] ({:.4}) {}", r.index, r.score, r.text))
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Json(SemanticRankResult {
            results,
            worker_ms,
            display,
        }))
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    Pan::default()
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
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

    #[test]
    fn disk_usage_validates_and_aggregates_sizes() {
        let mut bad = DiskUsageRequest {
            path: "relative/path".into(),
            limit: None,
        };
        assert!(bad.validate().is_err());
        let mut trav = DiskUsageRequest {
            path: "/tmp/../etc".into(),
            limit: None,
        };
        assert!(trav.validate().is_err());

        let tmp = tempfile::tempdir().unwrap();
        let sub = tmp.path().join("bigdir");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(sub.join("a.bin"), vec![0u8; 4096]).unwrap();
        std::fs::write(tmp.path().join("small.txt"), vec![0u8; 100]).unwrap();

        let mut req = DiskUsageRequest {
            path: tmp.path().to_str().unwrap().into(),
            limit: Some(5),
        };
        let limit = req.validate().unwrap();
        let res = scan_disk_usage(tmp.path(), limit).unwrap();
        assert_eq!(res.total_bytes, 4196);
        assert_eq!(res.entries.len(), 2);
        assert_eq!(res.entries[0].name, "bigdir");
        assert!(res.entries[0].is_dir);
        assert_eq!(res.entries[0].bytes, 4096);
        assert_eq!(res.entries[1].name, "small.txt");
    }

    #[test]
    fn semantic_rank_validates_bounds() {
        let mut empty_items = SemanticRankRequest {
            query: "test".into(),
            items: vec![],
            limit: None,
        };
        assert!(empty_items.validate().is_err());

        let mut valid = SemanticRankRequest {
            query: "  battery tuning  ".into(),
            items: vec!["a".into(), "b".into()],
            limit: Some(5),
        };
        let limit = valid.validate().unwrap();
        assert_eq!(valid.query, "battery tuning");
        assert_eq!(limit, 2);
    }
}
