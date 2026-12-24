//! atlas-tools: native Rust CLI and stdio MCP server for Atlas file search (es.exe),
//! disk usage (WizTree64), warm CPU RAG (EmbeddingGemma 300M + BGE-Reranker-v2-M3 via
//! llama-server.exe with idle sleep), and ONNX OCR (Aegle).

use serde::Serialize;
use serde_json::{Value, json};
use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const EMBED_PORT: u16 = 18091;
const RERANK_PORT: u16 = 18092;
const CALYPSO_IDLE_SECS: &str = "180";

#[derive(Debug, Serialize, PartialEq)]
struct DiskEntry {
    path: String,
    bytes: u64,
    size: String,
}

#[derive(Debug, Serialize)]
struct ScoredDoc {
    index: usize,
    score: f64,
    document: String,
}

fn model_root() -> PathBuf {
    if let Ok(val) = env::var("ATLAS_MODEL_ROOT") {
        if !val.trim().is_empty() {
            return PathBuf::from(val);
        }
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent().and_then(|p| p.parent()) {
            if parent.join("runtime").join("llama-server.exe").is_file() {
                return parent.to_path_buf();
            }
        }
    }
    PathBuf::from(r"D:\Models")
}

fn find_es(root: &Path) -> Option<PathBuf> {
    let local = root.join("tools").join("es").join("es.exe");
    if local.is_file() {
        return Some(local);
    }
    which_in_path("es.exe")
}

fn find_wiztree() -> Option<PathBuf> {
    if let Ok(val) = env::var("WIZTREE_EXE") {
        let p = PathBuf::from(val);
        if p.is_file() {
            return Some(p);
        }
    }
    for candidate in [r"C:\Program Files\WizTree\WizTree64.exe", r"D:\WizTree\WizTree64.exe"] {
        let p = PathBuf::from(candidate);
        if p.is_file() {
            return Some(p);
        }
    }
    which_in_path("WizTree64.exe")
}

fn which_in_path(name: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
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

fn cosine(a: &[f64], b: &[f64]) -> f64 {
    let mut dot = 0.0;
    let mut na = 0.0;
    let mut nb = 0.0;
    for (x, y) in a.iter().zip(b.iter()) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    let denom = na.sqrt() * nb.sqrt();
    if denom > 0.0 { dot / denom } else { 0.0 }
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

fn check_health(port: u16) -> bool {
    let url = format!("http://127.0.0.1:{port}/health");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_millis(400))
        .timeout_read(Duration::from_millis(800))
        .build();
    match agent.get(&url).call() {
        Ok(resp) => resp
            .into_json::<Value>()
            .ok()
            .and_then(|v| v.get("status").and_then(Value::as_str).map(|s| s == "ok"))
            .unwrap_or(false),
        Err(_) => false,
    }
}

fn ensure_warm_server(
    server_exe: &Path,
    model_path: &Path,
    port: u16,
    extra_args: &[&str],
) -> Result<u16, String> {
    if check_health(port) {
        return Ok(port);
    }
    let model_str = model_path.to_str().ok_or("non-UTF-8 model path")?;
    let exe_str = server_exe.to_str().ok_or("non-UTF-8 server path")?;
    let mut parts = vec![
        format!("\"{exe_str}\""),
        "--model".to_string(),
        format!("\"{model_str}\""),
        "--host".to_string(),
        "127.0.0.1".to_string(),
        "--port".to_string(),
        port.to_string(),
        "--threads".to_string(),
        "3".to_string(),
        "--ctx-size".to_string(),
        "2048".to_string(),
        "--load-mode".to_string(),
        "none".to_string(),
        "--sleep-idle-seconds".to_string(),
        CALYPSO_IDLE_SECS.to_string(),
    ];
    for arg in extra_args {
        parts.push((*arg).to_string());
    }
    let cmdline = parts.join(" ");

    #[cfg(windows)]
    {
        // Use WMI Win32_Process.Create so the daemon inherits zero stdio pipes from the caller.
        let ps_cmd = format!(
            "$s = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{{ShowWindow=[uint16]0}}; \
             $r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{{CommandLine='{}'; ProcessStartupInformation=$s}}; \
             if ($r.ReturnValue -ne 0) {{ exit 1 }}",
            cmdline.replace('\'', "''")
        );
        let status = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps_cmd])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| format!("failed to launch warm llama-server: {e}"))?;
        if !status.success() {
            return Err("Win32_Process.Create failed for warm llama-server".into());
        }
    }
    #[cfg(not(windows))]
    {
        let mut cmd = Command::new(server_exe);
        cmd.args(["--model", model_str, "--host", "127.0.0.1", "--port", &port.to_string(),
            "--threads", "3", "--ctx-size", "2048", "--load-mode", "none",
            "--sleep-idle-seconds", CALYPSO_IDLE_SECS]);
        cmd.args(extra_args);
        cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        cmd.spawn().map_err(|e| format!("failed to start llama-server: {e}"))?;
    }

    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        if check_health(port) {
            return Ok(port);
        }
        thread::sleep(Duration::from_millis(150));
    }
    Err("timed out waiting for warm llama-server health check".to_string())
}

fn post_json(port: u16, path: &str, body: Value) -> Result<Value, String> {
    let url = format!("http://127.0.0.1:{port}{path}");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(120))
        .build();
    let resp = agent
        .post(&url)
        .send_json(body)
        .map_err(|e| format!("HTTP request to {path} failed: {e}"))?;
    resp.into_json::<Value>()
        .map_err(|e| format!("invalid JSON from {path}: {e}"))
}

fn parse_wiztree_csv(content: &str, target: &str, top: usize) -> Vec<DiskEntry> {
    let norm_target = target.trim_end_matches('\\').to_ascii_lowercase();
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(content.trim_start_matches('\u{feff}').as_bytes());

    let mut seen_header = false;
    let mut rows = Vec::new();
    for rec in rdr.records().flatten() {
        let Some(first) = rec.get(0) else { continue };
        let name = first.trim();
        if !seen_header {
            if name.eq_ignore_ascii_case("file name") {
                seen_header = true;
            }
            continue;
        }
        let Some(size_str) = rec.get(1) else { continue };
        let Ok(bytes) = size_str.trim().parse::<u64>() else { continue };
        if name.trim_end_matches('\\').to_ascii_lowercase() == norm_target {
            continue;
        }
        rows.push(DiskEntry {
            path: name.to_string(),
            bytes,
            size: human_size(bytes),
        });
    }
    rows.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    rows.truncate(top);
    rows
}

fn run_find(root: &Path, query: &str, ext: Option<&str>, limit: usize) -> Result<Vec<String>, String> {
    let es = find_es(root)
        .ok_or("Missing es.exe. Install Everything CLI into D:\\Models\\tools\\es\\es.exe.")?;
    let capped = limit.clamp(1, 50);
    let mut cmd = Command::new(es);
    cmd.args(["-n", &capped.to_string(), query]);
    if let Some(e) = ext {
        if !e.trim().is_empty() {
            cmd.arg(format!("ext:{}", e.trim().trim_start_matches('.')));
        }
    }
    let out = cmd.output().map_err(|e| format!("failed to run es.exe: {e}"))?;
    if !out.status.success() {
        if out.status.code() == Some(8) {
            return Err("Everything IPC window not found. Start the Everything desktop app first.".into());
        }
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let msg = if err.is_empty() {
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        } else {
            err
        };
        return Err(if msg.is_empty() {
            format!("es.exe exited with {}", out.status)
        } else {
            msg
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(ToString::to_string)
        .collect())
}

fn run_disk(target: &str, top: usize, include_files: bool) -> Result<Vec<DiskEntry>, String> {
    let wiz = find_wiztree()
        .ok_or("WizTree64.exe not found. Set WIZTREE_EXE or install WizTree.")?;
    let capped = top.clamp(1, 30);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let csv_path = env::temp_dir().join(format!("atlas-wiztree-{}-{stamp}.csv", std::process::id()));
    let export_arg = format!("/export={}", csv_path.display());

    let status = Command::new(&wiz)
        .args([
            target,
            export_arg.as_str(),
            "/admin=0",
            "/sortby=1",
            "/exportfolders=1",
            if include_files { "/exportfiles=1" } else { "/exportfiles=0" },
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("failed to run WizTree64.exe: {e}"))?;

    let content = fs::read_to_string(&csv_path);
    let _ = fs::remove_file(&csv_path);

    if !status.success() {
        return Err(format!("WizTree64.exe exited with {status}"));
    }
    let content = content.map_err(|e| format!("WizTree export missing or unreadable: {e}"))?;
    Ok(parse_wiztree_csv(&content, target, capped))
}

fn run_embed(root: &Path, query: &str, docs: &[String]) -> Result<Vec<ScoredDoc>, String> {
    if docs.is_empty() {
        return Err("embed requires at least one candidate document".into());
    }
    let server_exe = root.join("runtime").join("llama-server.exe");
    let model = root.join("tools").join("rag").join("embeddinggemma-300M-Q8_0.gguf");
    if !server_exe.is_file() {
        return Err(format!("Missing llama-server.exe at {}", server_exe.display()));
    }
    if !model.is_file() {
        return Err(format!("Missing embedding model at {}", model.display()));
    }

    let port = ensure_warm_server(&server_exe, &model, EMBED_PORT, &["--embedding", "--pooling", "mean"])?;
    let mut inputs = Vec::with_capacity(docs.len() + 1);
    inputs.push(query.to_string());
    inputs.extend(docs.iter().cloned());

    let res = post_json(port, "/v1/embeddings", json!({ "input": inputs }))?;
    let data = res
        .get("data")
        .and_then(Value::as_array)
        .ok_or("missing data array in embedding response")?;

    let mut indexed: Vec<(usize, Vec<f64>)> = Vec::with_capacity(data.len());
    for item in data {
        let idx = item.get("index").and_then(Value::as_u64).ok_or("missing index")? as usize;
        let vec: Vec<f64> = item
            .get("embedding")
            .and_then(Value::as_array)
            .ok_or("missing embedding")?
            .iter()
            .filter_map(Value::as_f64)
            .collect();
        indexed.push((idx, vec));
    }
    indexed.sort_by_key(|(idx, _)| *idx);
    let q_vec = &indexed.first().ok_or("empty embeddings")?.1;

    let mut scored: Vec<ScoredDoc> = docs
        .iter()
        .enumerate()
        .map(|(i, doc)| {
            let score = indexed
                .get(i + 1)
                .map(|(_, v)| round4(cosine(q_vec, v)))
                .unwrap_or(0.0);
            ScoredDoc {
                index: i,
                score,
                document: doc.clone(),
            }
        })
        .collect();
    scored.sort_by(|a, b| b.score.total_cmp(&a.score));
    Ok(scored)
}

fn run_rerank(root: &Path, query: &str, docs: &[String], top: usize) -> Result<Vec<ScoredDoc>, String> {
    if docs.is_empty() {
        return Err("rerank requires at least one candidate document".into());
    }
    let server_exe = root.join("runtime").join("llama-server.exe");
    let model = root.join("tools").join("rag").join("bge-reranker-v2-m3-Q4_K_M.gguf");
    if !server_exe.is_file() {
        return Err(format!("Missing llama-server.exe at {}", server_exe.display()));
    }
    if !model.is_file() {
        return Err(format!("Missing reranker model at {}", model.display()));
    }

    let port = ensure_warm_server(&server_exe, &model, RERANK_PORT, &["--reranking"])?;
    let res = post_json(
        port,
        "/v1/rerank",
        json!({
            "query": query,
            "documents": docs,
            "top_n": top.clamp(1, docs.len()),
        }),
    )?;
    let results = res
        .get("results")
        .and_then(Value::as_array)
        .ok_or("missing results array in rerank response")?;

    let mut out = Vec::with_capacity(results.len());
    for item in results {
        let idx = item.get("index").and_then(Value::as_u64).ok_or("missing index")? as usize;
        let score = item
            .get("relevance_score")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if let Some(doc) = docs.get(idx) {
            out.push(ScoredDoc {
                index: idx,
                score: round4(score),
                document: doc.clone(),
            });
        }
    }
    Ok(out)
}

fn run_ocr(root: &Path, path: &str, dpi: u32) -> Result<String, String> {
    let py = root.join("tools").join("ocr").join("env").join("Scripts").join("python.exe");
    let script = root.join("tools").join("ocr").join("aegle.py");
    if !py.is_file() || !script.is_file() {
        return Err("Aegle OCR runtime not installed under tools\\ocr.".into());
    }
    let out = Command::new(py)
        .args([
            script.to_str().ok_or("non-UTF-8 script path")?,
            path,
            "--dpi",
            &dpi.clamp(72, 300).to_string(),
        ])
        .output()
        .map_err(|e| format!("failed to run Aegle OCR: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { format!("aegle exited with {}", out.status) } else { err });
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn cmd_find(args: &[String], root: &Path) -> Result<(), String> {
    let mut query: Option<String> = None;
    let mut ext: Option<String> = None;
    let mut limit: usize = 20;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--ext" => { i += 1; ext = Some(args.get(i).ok_or("--ext requires a value")?.clone()); }
            "--limit" => {
                i += 1;
                limit = args.get(i).ok_or("--limit requires a value")?.parse().map_err(|_| "--limit must be an integer")?;
            }
            "--json" => as_json = true,
            other if other.starts_with('-') => return Err(format!("unknown flag: {other}")),
            other => {
                if query.is_none() { query = Some(other.to_string()); }
                else { return Err(format!("unexpected extra argument: {other}")); }
            }
        }
        i += 1;
    }
    let query = query.ok_or("usage: atlas-tools find <query> [--ext pdf] [--limit 20] [--json]")?;
    let results = run_find(root, &query, ext.as_deref(), limit)?;
    if as_json {
        println!("{}", serde_json::to_string_pretty(&json!({ "count": results.len(), "results": results })).unwrap());
    } else {
        for line in results { println!("{line}"); }
    }
    Ok(())
}

fn cmd_disk(args: &[String]) -> Result<(), String> {
    let mut target = r"D:\".to_string();
    let mut top: usize = 15;
    let mut include_files = false;
    let mut as_json = false;
    let mut got_path = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--top" => {
                i += 1;
                top = args.get(i).ok_or("--top requires a value")?.parse().map_err(|_| "--top must be an integer")?;
            }
            "--files" => include_files = true,
            "--json" => as_json = true,
            other if other.starts_with('-') => return Err(format!("unknown flag: {other}")),
            other => {
                if !got_path { target = other.to_string(); got_path = true; }
                else { return Err(format!("unexpected extra argument: {other}")); }
            }
        }
        i += 1;
    }
    let rows = run_disk(&target, top, include_files)?;
    if as_json {
        println!("{}", serde_json::to_string_pretty(&json!({ "target": target, "top": rows })).unwrap());
    } else {
        for r in rows { println!("{:>10}  {}", r.size, r.path); }
    }
    Ok(())
}

fn cmd_embed(args: &[String], root: &Path) -> Result<(), String> {
    if args.len() < 2 {
        return Err("usage: atlas-tools embed <query> <doc1> [doc2 ...]".into());
    }
    let scored = run_embed(root, &args[0], &args[1..])?;
    println!("{}", serde_json::to_string_pretty(&scored).unwrap());
    Ok(())
}

fn cmd_rerank(args: &[String], root: &Path) -> Result<(), String> {
    let mut top: usize = 5;
    let mut positional = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--top" => {
                i += 1;
                top = args.get(i).ok_or("--top requires a value")?.parse().map_err(|_| "--top must be an integer")?;
            }
            other if other.starts_with('-') => return Err(format!("unknown flag: {other}")),
            other => positional.push(other.to_string()),
        }
        i += 1;
    }
    if positional.len() < 2 {
        return Err("usage: atlas-tools rerank <query> <doc1> [doc2 ...] [--top 5]".into());
    }
    let out = run_rerank(root, &positional[0], &positional[1..], top)?;
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
    Ok(())
}

fn mcp_tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "atlas_find",
                "description": "Fast Windows filename search via Everything CLI (es.exe). Returns up to 50 matching paths.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Filename fragment or query" },
                        "ext": { "type": "string", "description": "Optional file extension filter (e.g. pdf, md)" },
                        "limit": { "type": "integer", "description": "Max results (1-50, default 20)" }
                    },
                    "required": ["query"]
                }
            },
            {
                "name": "atlas_disk",
                "description": "Capped disk usage breakdown via WizTree64 CLI. Returns top largest folders or files.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Drive or folder path (default D:\\)" },
                        "top": { "type": "integer", "description": "Max entries (1-30, default 15)" },
                        "files": { "type": "boolean", "description": "Include individual files as well as folders" }
                    }
                }
            },
            {
                "name": "atlas_embed",
                "description": "Rank candidate texts by semantic cosine similarity on Atlas CPU using warm Calypso (EmbeddingGemma 300M).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" },
                        "documents": { "type": "array", "items": { "type": "string" } }
                    },
                    "required": ["query", "documents"]
                }
            },
            {
                "name": "atlas_rerank",
                "description": "Cross-encoder rerank candidate texts on Atlas CPU using warm Calypso (BGE-Reranker-v2-M3).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" },
                        "documents": { "type": "array", "items": { "type": "string" } },
                        "top": { "type": "integer", "description": "Top N results to return (default 5)" }
                    },
                    "required": ["query", "documents"]
                }
            },
            {
                "name": "atlas_ocr",
                "description": "Extract text from a local image or PDF on Atlas CPU using Aegle (RapidOCR ONNX).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Absolute path to an image or PDF" },
                        "dpi": { "type": "integer", "description": "Render DPI for PDFs (72-300, default 150)" }
                    },
                    "required": ["path"]
                }
            }
        ]
    })
}

fn handle_mcp_call(root: &Path, params: &Value) -> Result<String, String> {
    let name = params.get("name").and_then(Value::as_str).ok_or("missing tool name")?;
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    match name {
        "atlas_find" => {
            let query = args.get("query").and_then(Value::as_str).ok_or("missing query")?;
            let ext = args.get("ext").and_then(Value::as_str);
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(20) as usize;
            let res = run_find(root, query, ext, limit)?;
            Ok(serde_json::to_string_pretty(&json!({ "count": res.len(), "results": res })).unwrap())
        }
        "atlas_disk" => {
            let path = args.get("path").and_then(Value::as_str).unwrap_or(r"D:\");
            let top = args.get("top").and_then(Value::as_u64).unwrap_or(15) as usize;
            let files = args.get("files").and_then(Value::as_bool).unwrap_or(false);
            let rows = run_disk(path, top, files)?;
            Ok(serde_json::to_string_pretty(&json!({ "target": path, "top": rows })).unwrap())
        }
        "atlas_embed" => {
            let query = args.get("query").and_then(Value::as_str).ok_or("missing query")?;
            let docs: Vec<String> = args
                .get("documents")
                .and_then(Value::as_array)
                .ok_or("missing documents array")?
                .iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect();
            let scored = run_embed(root, query, &docs)?;
            Ok(serde_json::to_string_pretty(&scored).unwrap())
        }
        "atlas_rerank" => {
            let query = args.get("query").and_then(Value::as_str).ok_or("missing query")?;
            let docs: Vec<String> = args
                .get("documents")
                .and_then(Value::as_array)
                .ok_or("missing documents array")?
                .iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect();
            let top = args.get("top").and_then(Value::as_u64).unwrap_or(5) as usize;
            let scored = run_rerank(root, query, &docs, top)?;
            Ok(serde_json::to_string_pretty(&scored).unwrap())
        }
        "atlas_ocr" => {
            let path = args.get("path").and_then(Value::as_str).ok_or("missing path")?;
            let dpi = args.get("dpi").and_then(Value::as_u64).unwrap_or(150) as u32;
            run_ocr(root, path, dpi)
        }
        other => Err(format!("unknown tool: {other}")),
    }
}

fn cmd_mcp(root: &Path) -> Result<(), String> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) if !l.trim().is_empty() => l,
            Ok(_) => continue,
            Err(_) => break,
        };
        let req: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let id = req.get("id").cloned();
        let method = req.get("method").and_then(Value::as_str).unwrap_or("");
        let Some(id) = id else { continue };

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "atlas-tools", "version": "0.1.0" }
                }
            }),
            "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
            "tools/list" => json!({ "jsonrpc": "2.0", "id": id, "result": mcp_tools_list() }),
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
                match handle_mcp_call(root, &params) {
                    Ok(text) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": { "content": [{ "type": "text", "text": text }] }
                    }),
                    Err(err) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": { "isError": true, "content": [{ "type": "text", "text": err }] }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Method not found: {method}") }
            }),
        };
        let _ = writeln!(stdout, "{}", serde_json::to_string(&response).unwrap());
        let _ = stdout.flush();
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: atlas-tools <find|disk|embed|rerank|mcp> [args...]");
        std::process::exit(2);
    }
    let root = model_root();
    let res = match args[0].as_str() {
        "find" => cmd_find(&args[1..], &root),
        "disk" => cmd_disk(&args[1..]),
        "embed" => cmd_embed(&args[1..], &root),
        "rerank" => cmd_rerank(&args[1..], &root),
        "mcp" => cmd_mcp(&root),
        other => Err(format!("unknown subcommand: {other}")),
    };
    if let Err(err) = res {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_human_sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(2048), "2.0 KB");
        assert_eq!(human_size(1_073_741_824), "1.0 GB");
    }

    #[test]
    fn computes_cosine_similarity() {
        assert!((cosine(&[1.0, 0.0], &[1.0, 0.0]) - 1.0).abs() < 1e-9);
        assert!(cosine(&[1.0, 0.0], &[0.0, 1.0]).abs() < 1e-9);
        assert_eq!(cosine(&[0.0, 0.0], &[1.0, 0.0]), 0.0);
    }

    #[test]
    fn parses_and_sorts_wiztree_csv() {
        let sample = "\u{feff}Generated by WizTree\nFile Name,Size,Allocated,Modified\nD:\\Models\\,3000,3000,2026\nD:\\Models\\small.txt,100,100,2026\nD:\\Models\\big.gguf,2048,2048,2026\nD:\\Models\\mid.bin,512,512,2026\n";
        let rows = parse_wiztree_csv(sample, "D:\\Models", 2);
        assert_eq!(
            rows,
            vec![
                DiskEntry { path: r"D:\Models\big.gguf".into(), bytes: 2048, size: "2.0 KB".into() },
                DiskEntry { path: r"D:\Models\mid.bin".into(), bytes: 512, size: "512 B".into() },
            ]
        );
    }

    #[test]
    fn exposes_five_mcp_tools() {
        let tools = mcp_tools_list()["tools"].as_array().unwrap().len();
        assert_eq!(tools, 5);
    }
}
