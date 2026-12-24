# Setting up Maia, Hyas, Calypso, and Aegle on Windows

This guide documents how I run specialized local models on [Atlas](../devices/atlas/README.md) with CPU-only llama.cpp, ONNX Runtime, and OpenCode 2.5.1. Because Atlas runs an Intel Core i5-2500K (4 cores, AVX1 only), 16 GB DDR3 RAM, and a GT 710 (unsupported by modern CUDA), every model stays compact and runs on CPU while heavier reasoning or multi-file coding stays on cloud providers or T3 Connect handoffs to Helios and Hermes.

## Directory layout

Place models and runtimes under `$ModelRoot` on `D:\Models` (outside this checkout and off the 120 GB `C:` SSD).

| Directory | Contents |
| --- | --- |
| `runtime` | Windows x64 CPU build of llama.cpp (`b13683`, auto-loads `ggml-cpu-sandybridge.dll`) |
| `bin` | Installed `control.ps1`, `atlas-tools.exe` (Rust CLI), `maia.cmd`, `hyas.cmd`, `calypso.cmd`, `atlas-files.cmd`, and `aegle.cmd` launchers |
| `state` | Local server API key (`secret`), process state files, and server logs |
| `tools\es` | Portable Everything CLI (`es.exe` 1.1.1.40) |
| `tools\rag` | Calypso weights (`embeddinggemma-300M-Q8_0.gguf`, `bge-reranker-v2-m3-Q4_K_M.gguf`) served via `atlas-tools.exe` |
| `tools\ocr` | Aegle (`aegle.py` and dedicated `uv` venv with `rapidocr-onnxruntime`, `pypdfium2`, and `pillow`) |
| `tmp` | Download chunks and scratch files |
| `.opencode\plugins` | Installed `atlas-tools.js` tool-filter plugin |

## Automated install

Run [provisioning/atlas-models.ps1](../provisioning/atlas-models.ps1) from the repository root:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\provisioning\atlas-models.ps1 -ModelRoot D:\Models
```

Pass `-Audit` first to preview missing files without downloading. Every archive and GGUF is checked against its pinned SHA-256 digest before use.

## Server and OpenCode settings

Maia and Hyas share the CPU llama.cpp server on IPv4 loopback (`127.0.0.1:18089`) with a private API key stored in `$ModelRoot\state\secret`.

| Setting | Reason |
| --- | --- |
| One loaded LLM at a time | Keeps RAM headroom comfortable on 16 GB DDR3 alongside Windows 11. |
| `--threads 3 --threads-batch 4` | On a 4-core/4-thread Sandy Bridge CPU, 3 decode threads avoid Windows scheduler contention (60% faster generation on Qwen3.5 2B and 34% faster on LFM3 1.7B), while 4 batch threads maximize prompt prefill. |
| `--load-mode none` | Reads the GGUF sequentially into RAM once instead of triggering random HDD page faults on `D:`. |
| `--parallel 1 --ctx-size 8192` | Dedicates the full 8K context window to the active turn without over-allocating KV RAM. |
| `--flash-attn on --cache-type-k q8_0 --cache-type-v q8_0` | Cuts KV cache memory pressure and bandwidth on DDR3. |
| `--cache-prompt --cache-ram 512` | Reuses the OpenCode system-prompt KV cache across turns to avoid repeating AVX1 prefill. |
| `--sleep-idle-seconds 600` | Unloads model weights after ten idle minutes while keeping the listener ready to wake. |
| `--jinja --reasoning off` | Enables structured tool calling and avoids slow chain-of-thought token waits on CPU. |

### Filter OpenCode tool schemas

Stripping unused T3 session and MCP tools is essential on Atlas because every extra 1,000 prompt tokens adds noticeable AVX1 prefill latency. [atlas-tools.mjs](../devices/atlas/opencode/atlas-tools.mjs) filters `context`, `compaction`, and `generate` hooks for `atlas/maia` and `atlas/hyas`:

- `maia` keeps only `read`, `glob`, `grep`, `websearch`, and `webfetch`.
- `hyas` and `build` keep only OpenCode native file, shell, and web tools.
- Helper (`title`, `compaction`) and unknown agents on Atlas models receive zero tools; other providers remain untouched.

Verify the plugin tests with:

```powershell
node --test devices\atlas\tests\atlas-tools.test.mjs
```

## Running and stopping

Add `D:\Models\bin` to your user `Path` (handled automatically by `atlas-models.ps1`).

| Command | Effect |
| --- | --- |
| `maia on` / `hyas on` | Start the requested assistant on `127.0.0.1:18089`, stopping the other assistant first if active. |
| `maia status` / `hyas status` | Check the saved process identity without sending a request. |
| `maia toggle` / `hyas toggle` | Start the assistant if off, or stop it if on. |
| `maia off` / `hyas off` | Stop the assistant and free RAM. |
| `<stdin> \| hyas summarize` / `maia review` | One-shot piped summarization or diff check (note: 2B diff review missed a seeded secret in benchmarks; use deterministic scanners or Helios/cloud for security review). |
| `calypso embed "<query>" "<doc1>" "<doc2>" ...` | Embed and rank candidate strings on CPU with warm `embeddinggemma-300M-Q8_0` (180 s idle sleep on `127.0.0.1:18091`). |
| `calypso rerank "<query>" "<doc1>" "<doc2>" ...` | Cross-encoder rerank candidate strings on CPU with warm `bge-reranker-v2-m3-Q4_K_M` (180 s idle sleep on `127.0.0.1:18092`). |
| `aegle <image-or-pdf> [--dpi 150] [--json]` | Extract text from an image or PDF on CPU via RapidOCR (`onnxruntime`). |
| `atlas-files find <query> [--ext pdf] [--limit 20]` | Search filenames via Everything CLI (`es.exe`) with capped output. |
| `atlas-files disk [D:\] [--top 15] [--files]` | Report top largest folders/files via `WizTree64.exe` CLI with capped output. |
| `atlas-tools.exe mcp` | Native Rust stdio MCP server registered in T3 Code as `atlas` (`atlas_find`, `atlas_disk`, `atlas_embed`, `atlas_rerank`, `atlas_ocr`). |

## Recommended Windows tweaks

- Set Windows Power Plan to **High Performance** so the i5-2500K holds boost clocks during prefill.
- Add a Windows Defender folder exclusion for `D:\Models` so Defender does not scan multi-gigabyte GGUFs on every cold load.
- Run **Defragment and Optimize Drives** on `D:` after downloading a new batch of GGUFs to keep sequential HDD read speed high.
