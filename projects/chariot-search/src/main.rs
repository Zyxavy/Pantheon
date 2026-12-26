use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    net::{Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

const MODEL: &str = "Qwen3-Embedding-0.6B-Q8_0.gguf";
const EMBED_PORT: u16 = 18090;
#[cfg(windows)]
const SERVER_BIN: &str = "llama-server.exe";
#[cfg(not(windows))]
const SERVER_BIN: &str = "llama-server";

fn resolve_model_root(exe: &Path) -> Result<PathBuf> {
    if let Ok(override_root) = env::var("CHARIOT_MODEL_ROOT") {
        let trimmed = override_root.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }
    exe.parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .context("Install under the model directory or set CHARIOT_MODEL_ROOT")
}

fn resolve_key_path(root: &Path) -> PathBuf {
    let primary = root.join("state/secret");
    if primary.is_file() {
        return primary;
    }
    let pan_key = root.join("private/api.key");
    if pan_key.is_file() {
        return pan_key;
    }
    primary
}

fn resolve_model_path(root: &Path) -> PathBuf {
    let primary = root.join(MODEL);
    if primary.is_file() {
        return primary;
    }
    let pan_model = root.join("models").join(MODEL);
    if pan_model.is_file() {
        return pan_model;
    }
    primary
}

fn resolve_runtime_dir(root: &Path) -> PathBuf {
    for rel in ["chariot/cpu", "runtime", "runtime/b13576"] {
        let dir = root.join(rel);
        if dir.join(SERVER_BIN).is_file() {
            return dir;
        }
    }
    root.join("runtime")
}

fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s))
}

#[derive(serde::Serialize, serde::Deserialize)]
struct EmbedState {
    pid: u32,
    port: u16,
}

struct EmbedClient {
    base: String,
    key: String,
    agent: ureq::Agent,
}

impl EmbedClient {
    fn connect_or_start(root: &Path) -> Result<Self> {
        let key_path = resolve_key_path(root);
        let key = fs::read_to_string(&key_path)
            .with_context(|| format!("Missing server key at {}", key_path.display()))?
            .trim()
            .to_string();
        ensure!(!key.is_empty(), "Empty server key");
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, EMBED_PORT));
        let base = format!("http://{addr}");
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(90))
            .build();

        if Self::is_healthy(&agent, addr, &base) {
            return Ok(Self { base, key, agent });
        }

        let runtime = resolve_runtime_dir(root);
        let server_exe = runtime.join(SERVER_BIN);
        ensure!(
            server_exe.is_file(),
            "Missing {SERVER_BIN} under {}",
            runtime.display()
        );
        let model_path = resolve_model_path(root);
        ensure!(
            model_path.is_file(),
            "Missing embedding model {}",
            model_path.display()
        );

        let pid = Self::spawn_detached(&server_exe, &runtime, &model_path, &key_path)?;
        for _ in 0..300 {
            if Self::is_healthy(&agent, addr, &base) {
                let state_dir = root.join("state");
                let _ = fs::create_dir_all(&state_dir);
                let state_path = state_dir.join("chariot-embed.json");
                let tmp = state_dir.join(format!("chariot-embed.{}.tmp", std::process::id()));
                let _ = fs::write(
                    &tmp,
                    serde_json::to_string_pretty(&EmbedState {
                        pid,
                        port: EMBED_PORT,
                    })?,
                )
                .and_then(|_| fs::rename(&tmp, &state_path));
                return Ok(Self { base, key, agent });
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        anyhow::bail!("Embedding server startup timed out")
    }

    #[cfg(windows)]
    fn spawn_detached(
        server_exe: &Path,
        runtime: &Path,
        model_path: &Path,
        key_path: &Path,
    ) -> Result<u32> {
        let cmdline = format!(
            "\"{}\" -m \"{}\" --api-key-file \"{}\" --device none --embedding --pooling last -t 8 -tb 12 -c 4096 -b 2048 -ub 2048 -np 1 --no-warmup --sleep-idle-seconds 600 --host 127.0.0.1 --port {}",
            server_exe.display(),
            model_path.display(),
            key_path.display(),
            EMBED_PORT
        );
        let ps = format!(
            "$s = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{{ShowWindow=[uint16]0}}; $c = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{{CommandLine='{}'; CurrentDirectory='{}'; ProcessStartupInformation=$s}}; if ($c.ReturnValue -ne 0) {{ throw \"Create failed: $($c.ReturnValue)\" }}; $c.ProcessId",
            cmdline.replace('\'', "''"),
            runtime.display().to_string().replace('\'', "''")
        );
        let out = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .stdin(Stdio::null())
            .output()
            .context("Failed launching detached CPU embedding server")?;
        ensure!(
            out.status.success(),
            "Failed starting CPU embedding server: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
        let pid: u32 = String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse()
            .context("Invalid PID from detached launch")?;
        Ok(pid)
    }

    #[cfg(not(windows))]
    fn spawn_detached(
        server_exe: &Path,
        runtime: &Path,
        model_path: &Path,
        key_path: &Path,
    ) -> Result<u32> {
        let child = Command::new(server_exe)
            .current_dir(runtime)
            .arg("-m")
            .arg(model_path)
            .arg("--api-key-file")
            .arg(key_path)
            .args([
                "--device",
                "none",
                "--embedding",
                "--pooling",
                "last",
                "-t",
                "8",
                "-tb",
                "12",
                "-c",
                "4096",
                "-b",
                "2048",
                "-ub",
                "2048",
                "-np",
                "1",
                "--no-warmup",
                "--sleep-idle-seconds",
                "600",
                "--host",
                "127.0.0.1",
                "--port",
                &EMBED_PORT.to_string(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(child.id())
    }

    fn is_healthy(agent: &ureq::Agent, addr: SocketAddr, base: &str) -> bool {
        std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(40)).is_ok()
            && agent
                .get(&format!("{base}/health"))
                .timeout(Duration::from_millis(500))
                .call()
                .is_ok()
    }

    fn stop(root: &Path) -> Result<()> {
        let state_path = root.join("state/chariot-embed.json");
        let Ok(raw) = fs::read_to_string(&state_path) else {
            println!("Embedding server is off.");
            return Ok(());
        };
        if let Ok(state) = serde_json::from_str::<EmbedState>(&raw) {
            #[cfg(windows)]
            {
                let _ = Command::new("powershell.exe")
                    .args([
                        "-NoProfile",
                        "-NonInteractive",
                        "-Command",
                        &format!(
                            "$p = Get-Process -Id {} -ErrorAction SilentlyContinue; if ($p -and $p.ProcessName -eq 'llama-server') {{ $p.Kill() }}",
                            state.pid
                        ),
                    ])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
            #[cfg(not(windows))]
            {
                let _ = Command::new("kill")
                    .arg(state.pid.to_string())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
        let _ = fs::remove_file(&state_path);
        println!("Embedding server is off.");
        Ok(())
    }

    fn embed(&self, input: &[String]) -> Result<Vec<Vec<f32>>> {
        let v: Value = self
            .agent
            .post(&format!("{}/v1/embeddings", self.base))
            .set("Authorization", &format!("Bearer {}", self.key))
            .send_json(json!({"input": input, "model": MODEL}))?
            .into_json()?;
        let data = v["data"].as_array().context("Missing embeddings")?;
        ensure!(data.len() == input.len(), "Incomplete batch");
        data.iter()
            .enumerate()
            .map(|(i, x)| {
                ensure!(x["index"] == i, "Unexpected embedding order");
                let a: Vec<f32> = serde_json::from_value(x["embedding"].clone())?;
                ensure!(
                    a.len() == 1024 && a.iter().all(|n| n.is_finite()),
                    "Invalid embedding"
                );
                Ok(a)
            })
            .collect()
    }
}

fn words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    for w in s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        let mut start = 0;
        for (i, c) in w.char_indices() {
            if i > 0 && c.is_uppercase() && w[..i].ends_with(char::is_lowercase) {
                out.push(w[start..i].to_lowercase());
                start = i;
            }
        }
        out.push(w[start..].to_lowercase());
        if start > 0 {
            out.push(w.to_lowercase());
        }
    }
    out
}

fn is_boundary(line: &str, is_md: bool) -> bool {
    let t = line.trim();
    if is_md && t.starts_with('#') {
        return true;
    }
    let first = t.split_whitespace().next().unwrap_or("");
    matches!(
        first,
        "fun"
            | "fn"
            | "pub"
            | "def"
            | "async"
            | "class"
            | "struct"
            | "function"
            | "export"
            | "interface"
            | "object"
            | "enum"
            | "trait"
            | "impl"
            | "suspend"
            | "private"
            | "internal"
            | "override"
    )
}

fn locate_chunk(path: &str, text: &str, terms: &HashSet<String>) -> (usize, usize, usize, String) {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return (1, 1, 1, String::new());
    }
    let is_md = path.ends_with(".md");
    let mut spans: Vec<(usize, usize)> = Vec::new();
    if lines.len() <= 120 {
        spans.push((0, lines.len()));
    } else {
        let mut start = 0;
        while start < lines.len() {
            let max_end = (start + 100).min(lines.len());
            let mut end = max_end;
            if max_end < lines.len() {
                let min_split = (start + 50).min(max_end);
                if let Some(pos) = (min_split..max_end)
                    .rev()
                    .find(|&i| is_boundary(lines[i], is_md))
                {
                    end = pos;
                } else if let Some(pos) = (min_split..max_end)
                    .rev()
                    .find(|&i| lines[i].trim().is_empty())
                {
                    end = pos + 1;
                }
            }
            if end <= start {
                end = max_end;
            }
            spans.push((start, end));
            start = end;
        }
    }

    let (best_start, best_end) = spans
        .into_iter()
        .max_by_key(|&(s, e)| {
            let mut matched = HashSet::new();
            let mut total_hits = 0usize;
            for line in &lines[s..e] {
                for w in words(line) {
                    if terms.contains(&w) {
                        matched.insert(w);
                        total_hits += 1;
                    }
                }
            }
            (matched.len(), total_hits, std::cmp::Reverse(s))
        })
        .unwrap_or((0, lines.len()));

    let (best_line, excerpt) = lines[best_start..best_end]
        .iter()
        .enumerate()
        .max_by_key(|(offset, l)| {
            let tokens: HashSet<_> = words(l).into_iter().collect();
            (
                tokens.intersection(terms).count(),
                std::cmp::Reverse(*offset),
            )
        })
        .map(|(offset, l)| {
            (
                best_start + offset + 1,
                l.trim().chars().take(160).collect(),
            )
        })
        .unwrap_or((best_start + 1, String::new()));

    (best_start + 1, best_end, best_line, excerpt)
}

struct File {
    path: String,
    text: String,
    outline: String,
}

fn files() -> Result<Vec<File>> {
    let output = Command::new("git")
        .args(["ls-files", "-z", "--cached", "--deduplicate", "--", "."])
        .output()?;
    ensure!(output.status.success(), "Run inside a Git worktree");
    let mut files = vec![];
    let base = env::current_dir()?.canonicalize()?;
    for path in std::str::from_utf8(&output.stdout)?.split_terminator('\0') {
        let p = Path::new(path);
        if !matches!(
            p.extension().and_then(|x| x.to_str()),
            Some(
                "kt" | "kts"
                    | "java"
                    | "rs"
                    | "py"
                    | "ts"
                    | "tsx"
                    | "js"
                    | "jsx"
                    | "cjs"
                    | "mjs"
                    | "md"
                    | "svelte"
                    | "ps1"
                    | "go"
                    | "cs"
                    | "cpp"
                    | "c"
                    | "h"
                    | "swift"
                    | "dart"
                    | "vue"
            )
        ) {
            continue;
        }
        let Ok(m) = p.symlink_metadata() else {
            continue;
        };
        if !m.is_file() || m.len() > 512 * 1024 || !p.canonicalize()?.starts_with(&base) {
            continue;
        }
        let Ok(text) = fs::read_to_string(p) else {
            continue;
        };
        let names = text
            .lines()
            .filter_map(|l| {
                let l = l.trim();
                if l.starts_with('#') && path.ends_with(".md") {
                    return Some(l);
                }
                let mut parts = l.split_whitespace();
                parts.find(|w| {
                    matches!(
                        *w,
                        "fun"
                            | "fn"
                            | "def"
                            | "class"
                            | "struct"
                            | "function"
                            | "interface"
                            | "object"
                            | "enum"
                            | "trait"
                    )
                })?;
                parts.next()?.split(['(', '<', ':', '{']).next()
            })
            .take(16)
            .collect::<Vec<_>>()
            .join(" ");
        let outline = format!(
            "{} {}",
            path.chars()
                .rev()
                .take(110)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>(),
            names.chars().take(180).collect::<String>()
        );
        files.push(File {
            path: path.into(),
            text,
            outline,
        });
    }
    ensure!(!files.is_empty(), "No eligible tracked files");
    Ok(files)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Document {
    path: String,
    terms: HashMap<String, u32>,
    length: usize,
    vector: Vec<f32>,
}

fn document(f: File, vector: Vec<f32>) -> Document {
    let mut terms = HashMap::new();
    let mut length = 0;
    let path_terms = words(&f.path);
    for word in words(&f.text).into_iter().chain(
        path_terms
            .iter()
            .cycle()
            .take(path_terms.len() * 3)
            .cloned(),
    ) {
        *terms.entry(word).or_default() += 1;
        length += 1;
    }
    Document {
        path: f.path,
        terms,
        length,
        vector,
    }
}

fn snapshot() -> Result<String> {
    let mut digest = Sha256::new();
    digest.update(MODEL);
    for args in [
        &["ls-files", "-s", "-z", "--", "."][..],
        &[
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--binary",
            "--",
            ".",
        ],
    ] {
        let output = Command::new("git").args(args).output()?;
        ensure!(output.status.success(), "Cannot read Git state");
        digest.update(output.stdout);
    }
    Ok(format!("{:x}", digest.finalize()))
}

fn cache_key(f: &File) -> String {
    hash(&format!("{MODEL}\n{}", f.outline))
}

fn build(root: &Path, dir: &Path) -> Result<Vec<Document>> {
    let files = files()?;
    let mut vectors = vec![vec![]; files.len()];
    let mut pending = vec![];
    for (i, f) in files.iter().enumerate() {
        let p = dir.join(cache_key(f));
        if let Ok(b) = fs::read(&p)
            && b.len() == 4096
        {
            vectors[i] = b
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| f32::from_le_bytes(*c))
                .collect();
        } else {
            pending.push((i, p));
        }
    }
    eprintln!("{} files, {} outlines to embed", files.len(), pending.len());
    if !pending.is_empty() {
        let client = EmbedClient::connect_or_start(root)?;
        for (n, batch) in pending.chunks(8).enumerate() {
            let inputs: Vec<_> = batch
                .iter()
                .map(|(i, _)| files[*i].outline.clone())
                .collect();
            for ((i, p), v) in batch.iter().zip(client.embed(&inputs)?) {
                fs::write(
                    p,
                    v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>(),
                )?;
                vectors[*i] = v;
            }
            if n % 20 == 19 {
                eprintln!("{} outlines indexed", (n + 1) * 8);
            }
        }
    }
    Ok(files
        .into_iter()
        .zip(vectors)
        .map(|(f, v)| document(f, v))
        .collect())
}

fn index(root: &Path, refresh: bool) -> Result<Vec<Document>> {
    let dir = root
        .join("chariot/index")
        .join(hash(&env::current_dir()?.canonicalize()?.to_string_lossy()));
    fs::create_dir_all(&dir)?;
    let version = snapshot()?;
    let cache = dir.join("v1.bin");
    if !refresh
        && let Ok(bytes) = fs::read(&cache)
        && let Ok((key, docs)) = postcard::from_bytes::<(String, Vec<Document>)>(&bytes)
        && key == version
    {
        return Ok(docs);
    }
    let docs = build(root, &dir)?;
    ensure!(
        version == snapshot()?,
        "Project changed during indexing. Retry the query."
    );
    let tmp = dir.join(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, postcard::to_stdvec(&(&version, &docs))?)?;
    fs::rename(tmp, cache)?;
    Ok(docs)
}

fn bm25(docs: &[Document], q: &str) -> Vec<f32> {
    let count = docs.len() as f32;
    let avg = (docs.iter().map(|d| d.length).sum::<usize>() as f32 / count).max(1.0);
    let mut scores = vec![0.; docs.len()];
    for word in words(q)
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>()
    {
        let df = docs.iter().filter(|d| d.terms.contains_key(&word)).count() as f32;
        let idf = ((count + 1.) / (df + 0.5)).ln();
        for (d, s) in docs.iter().zip(&mut scores) {
            if let Some(&freq) = d.terms.get(&word) {
                let tf = freq as f32;
                *s += idf * tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * d.length as f32 / avg));
            }
        }
    }
    scores
}

fn ranked(scores: &[f32]) -> Vec<usize> {
    let mut ids: Vec<_> = (0..scores.len()).collect();
    ids.sort_by(|&i, &j| scores[j].total_cmp(&scores[i]));
    ids
}

fn fuse(lex: &[f32], dense: &[f32]) -> Vec<usize> {
    let mut scores = vec![0.; lex.len()];
    for list in [lex, dense] {
        for (r, i) in ranked(list).into_iter().enumerate() {
            if list[i] > 0. {
                scores[i] += 1. / (61 + r) as f32;
            }
        }
    }
    ranked(&scores)
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let mode = args
        .next()
        .context("Expected --semantic, --keywords, --index, or --stop-embed")?;
    ensure!(
        matches!(
            mode.as_str(),
            "--index" | "--semantic" | "--keywords" | "--stop-embed"
        ),
        "Unknown option"
    );
    let exe = env::current_exe()?;
    let root = resolve_model_root(&exe)?;
    if mode == "--stop-embed" {
        return EmbedClient::stop(&root);
    }

    let q = args.next().unwrap_or_default();
    let json_out = args.next().as_deref() == Some("--json");
    ensure!(
        mode == "--index" || (!q.trim().is_empty() && q.len() <= 1024),
        "Supply a question of 1 to 1024 bytes"
    );

    if mode == "--semantic" {
        let _ = EmbedClient::connect_or_start(&root)?;
    }
    let (docs, query) = std::thread::scope(|scope| -> Result<_> {
        let worker = (mode == "--semantic").then(|| {
            scope.spawn(|| -> Result<_> {
                let input = format!(
                    "Instruct: Retrieve source code or documentation that answers this question\nQuery: {q}"
                );
                let client = EmbedClient::connect_or_start(&root)?;
                Ok(client.embed(&[input])?.remove(0))
            })
        });
        let docs = index(&root, mode == "--index")?;
        let query = match worker {
            Some(handle) => Some(
                handle
                    .join()
                    .map_err(|_| anyhow::anyhow!("Query worker stopped"))??,
            ),
            None => None,
        };
        Ok((docs, query))
    })?;

    if mode == "--index" {
        println!("Indexed {} files", docs.len());
        return Ok(());
    }

    let lex = bm25(&docs, &q);
    let ids = if let Some(query) = query {
        let dense: Vec<_> = docs
            .iter()
            .map(|d| query.iter().zip(&d.vector).map(|(a, b)| a * b).sum())
            .collect();
        fuse(&lex, &dense)
    } else {
        ranked(&lex).into_iter().filter(|&i| lex[i] > 0.).collect()
    };

    let terms: HashSet<_> = words(&q).into_iter().collect();
    let mut hits = Vec::new();
    for i in ids.into_iter().take(8) {
        let path = &docs[i].path;
        let p = Path::new(path);
        if p.is_absolute()
            || p.components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
            || !p
                .canonicalize()?
                .starts_with(env::current_dir()?.canonicalize()?)
        {
            continue;
        }
        let text = fs::read_to_string(p)?;
        let (start_line, end_line, line, excerpt) = locate_chunk(path, &text, &terms);
        hits.push(json!({
            "path": path,
            "start_line": start_line,
            "end_line": end_line,
            "line": line,
            "excerpt": excerpt,
        }));
    }

    if json_out {
        println!("{}", serde_json::to_string_pretty(&hits)?);
    } else {
        for h in &hits {
            println!(
                "{}:{}-{} (L{}): {}",
                h["path"].as_str().unwrap_or(""),
                h["start_line"].as_u64().unwrap_or(1),
                h["end_line"].as_u64().unwrap_or(1),
                h["line"].as_u64().unwrap_or(1),
                h["excerpt"].as_str().unwrap_or(""),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_symbols() {
        assert_eq!(words("userName_id"), ["user", "name", "username", "id"]);
    }

    #[test]
    fn overlap_wins() {
        assert_eq!(fuse(&[3., 2., 0.], &[0., 2., 3.])[0], 1);
    }

    #[test]
    fn exact_term() {
        let docs = ["a", "b"].map(|path| {
            document(
                File {
                    path: path.into(),
                    text: path.into(),
                    outline: String::new(),
                },
                vec![],
            )
        });
        assert_eq!(ranked(&bm25(&docs, "b"))[0], 1);
    }

    #[test]
    fn locates_matching_chunk() {
        let mut lines = Vec::new();
        for f in 0..4 {
            lines.push(format!("fn func_{f}() {{"));
            for j in 0..55 {
                let body = if f == 2 && j == 10 {
                    "    retry_upload_queue();"
                } else {
                    "    let noop = 1;"
                };
                lines.push(body.into());
            }
            lines.push("}".into());
        }
        let text = lines.join("\n");
        let terms: HashSet<_> = words("retry upload").into_iter().collect();
        let (s, e, line, excerpt) = locate_chunk("sync.rs", &text, &terms);
        assert!(s > 100 && e < lines.len());
        assert!(line >= s && line <= e);
        assert!(excerpt.contains("retry_upload_queue"));
    }

    #[test]
    fn resolves_pan_fallback_paths() {
        let tmp = env::temp_dir().join(format!("chariot-search-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("private")).unwrap();
        fs::create_dir_all(tmp.join("models")).unwrap();
        fs::create_dir_all(tmp.join("runtime/b13576")).unwrap();
        fs::write(tmp.join("private/api.key"), "secret").unwrap();
        fs::write(tmp.join("models").join(MODEL), "stub").unwrap();
        fs::write(tmp.join("runtime/b13576").join(SERVER_BIN), "stub").unwrap();

        assert_eq!(resolve_key_path(&tmp), tmp.join("private/api.key"));
        assert_eq!(resolve_model_path(&tmp), tmp.join("models").join(MODEL));
        assert_eq!(resolve_runtime_dir(&tmp), tmp.join("runtime/b13576"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
