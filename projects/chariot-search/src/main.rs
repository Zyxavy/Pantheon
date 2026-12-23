use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    net::TcpListener,
    path::Path,
    process::{Child, Command, Stdio},
    time::Duration,
};

const MODEL: &str = "Qwen3-Embedding-0.6B-Q8_0.gguf";
fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s))
}
struct Server(Child, String, ureq::Agent);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Server {
    fn start(root: &Path) -> Result<Self> {
        let addr = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))?.local_addr()?;
        let cpu = root.join("chariot/cpu");
        let runtime = if cpu.join("llama-server.exe").is_file() {
            cpu
        } else {
            root.join("runtime")
        };
        let child = Command::new(runtime.join("llama-server.exe"))
            .current_dir(runtime)
            .arg("-m")
            .arg(root.join(MODEL))
            .args([
                "--device",
                "none",
                "--embedding",
                "--pooling",
                "last",
                "-t",
                "6",
                "-tb",
                "8",
                "-c",
                "4096",
                "-b",
                "2048",
                "-ub",
                "2048",
                "-np",
                "1",
                "--no-warmup",
                "--host",
                &addr.ip().to_string(),
                "--port",
                &addr.port().to_string(),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut s = Self(
            child,
            format!("http://{addr}"),
            ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(90))
                .build(),
        );
        for _ in 0..300 {
            ensure!(
                s.0.try_wait()?.is_none(),
                "Embedding server exited. Check the runtime and {MODEL}"
            );
            if std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(40)).is_ok()
                && s.2.get(&format!("{}/health", s.1)).call().is_ok()
            {
                return Ok(s);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        anyhow::bail!("Embedding startup timed out")
    }
    fn embed(&mut self, input: &[String]) -> Result<Vec<Vec<f32>>> {
        ensure!(self.0.try_wait()?.is_none(), "Server stopped");
        let v: Value = self
            .2
            .post(&format!("{}/v1/embeddings", self.1))
            .send_json(json!({"input":input,"model":MODEL}))?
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
            out.push(w.to_lowercase())
        }
    }
    out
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
    // Give path components three occurrences to help distinguish similarly named files.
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
            pending.push((i, p))
        }
    }
    eprintln!("{} files, {} outlines to embed", files.len(), pending.len());
    if !pending.is_empty() {
        let mut server = Server::start(root)?;
        for (n, batch) in pending.chunks(6).enumerate() {
            let inputs: Vec<_> = batch
                .iter()
                .map(|(i, _)| files[*i].outline.clone())
                .collect();
            for ((i, p), v) in batch.iter().zip(server.embed(&inputs)?) {
                fs::write(
                    p,
                    v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>(),
                )?;
                vectors[*i] = v;
            }
            if n % 20 == 19 {
                eprintln!("{} outlines indexed", (n + 1) * 6)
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
    let avg = docs.iter().map(|d| d.length).sum::<usize>() as f32 / count;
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
                scores[i] += 1. / (61 + r) as f32
            }
        }
    }
    ranked(&scores)
}
fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let mode = args
        .next()
        .context("Expected --semantic, --keywords or --index")?;
    ensure!(
        matches!(mode.as_str(), "--index" | "--semantic" | "--keywords"),
        "Unknown option"
    );
    let q = args.next().unwrap_or_default();
    ensure!(
        mode == "--index" || (!q.trim().is_empty() && q.len() <= 1024),
        "Supply a question of 1 to 1024 bytes"
    );
    let exe = env::current_exe()?;
    let root = exe
        .parent()
        .and_then(Path::parent)
        .context("Install under the model directory")?;
    // Load the project snapshot while the CPU server embeds the question.
    let (docs, query) = std::thread::scope(|scope| -> Result<_> {
        let worker = (mode == "--semantic").then(|| scope.spawn(|| -> Result<_> {
            let input = format!("Instruct: Retrieve source code or documentation that answers this question\nQuery: {q}");
            Ok(Server::start(root)?.embed(&[input])?.remove(0))
        }));
        let docs = index(root, mode == "--index")?;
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
        let (line, excerpt) = text
            .lines()
            .enumerate()
            .max_by_key(|(n, l)| {
                let tokens: HashSet<_> = words(l).into_iter().collect();
                (tokens.intersection(&terms).count(), std::cmp::Reverse(*n))
            })
            .unwrap_or((0, ""));
        println!(
            "{}:{}: {}",
            path,
            line + 1,
            excerpt.trim().chars().take(160).collect::<String>()
        );
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_symbols() {
        assert_eq!(words("userName_id"), ["user", "name", "username", "id"])
    }
    #[test]
    fn overlap_wins() {
        assert_eq!(fuse(&[3., 2., 0.], &[0., 2., 3.])[0], 1)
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
        assert_eq!(ranked(&bm25(&docs, "b"))[0], 1)
    }
}
