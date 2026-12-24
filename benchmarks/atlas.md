# Atlas local benchmarks

Measured on [Atlas](../devices/atlas/README.md) (Intel Core i5-2500K 4C/4T, 16 GB DDR3, GT 710 unused, Windows 11 Home, `D:` 1 TB 7200 RPM HDD) with `llama.cpp b13683` Windows x64 CPU (`ggml-cpu-sandybridge.dll`).

## LLM throughput (`llama-bench`)

All runs used `-p 256 -n 64 -r 2 -lm none -fa on -ctk q8_0 -ctv q8_0`.

| Model | Size | Threads | Prefill (`pp256`) | Generation (`tg64`) | Notes |
| --- | ---: | ---: | ---: | ---: | --- |
| `Qwen3.5-2B-Q4_K_M` | 1.18 GiB | 3 | 35.49 tok/s | **7.90 tok/s** | Selected for **Maia** (`+60.6%` tg64 vs 4 threads) |
| `Qwen3.5-2B-Q4_K_M` | 1.18 GiB | 4 | 34.12 tok/s | 4.92 tok/s | OS thread contention on 4C/4T CPU |
| `LFM3-1.7B-Q4_K_M` | 1.02 GiB | 3 | 34.14 tok/s | **10.81 tok/s** | Selected for **Hyas** (`+57%` pp256 vs Q4_0) |
| `LFM3-1.7B-Q4_K_M` | 1.02 GiB | 4 | **44.79 tok/s** | 8.05 tok/s | Motivates `--threads 3 --threads-batch 4` |
| `LFM3-1.7B-QAD-Q4_0` | 993 MiB | 3 | 21.74 tok/s | 12.17 tok/s | Faster decode, much slower prefill; removed |

### Key takeaway

On a 4-core/4-thread Sandy Bridge CPU running Windows 11, using `--threads 3 --threads-batch 4` avoids OS scheduler contention during token generation while still using all 4 cores for prompt prefill.

## Specialist and workflow latency (cold vs warm)

Warm Calypso servers bind `127.0.0.1:18091` (embed) and `127.0.0.1:18092` (rerank) with `--sleep-idle-seconds 180` via `Win32_Process.Create`.

| Workflow | Model / Runtime | Cold | Warm | Result / Viability |
| --- | --- | ---: | ---: | --- |
| **Calypso** (`embed`) | `embeddinggemma-300M-Q8_0` (`atlas-tools.exe`) | 2.83 s | **213 ms** | Top match `0.5238` vs `0.3436`; **viable** |
| **Calypso** (`rerank`) | `bge-reranker-v2-m3-Q4_K_M` (`atlas-tools.exe`) | 4.25 s | **509 ms** | Top match `-5.42` vs `-10.64`; **viable** |
| **Rust MCP** (`atlas-tools mcp`) | 3 JSON-RPC calls incl. warm `atlas_embed` | — | **124 ms** | Registered in T3 Code as `atlas`; **viable** |
| **Aegle** (`ocr`) | `rapidocr-onnxruntime 1.4.4` (`onnxruntime 1.32.0`) | 6.19 s | — | Exact text match on PNG; **viable** |
| **Hyas** (`summarize`) | `LFM3-1.7B-Q4_K_M` (`hyas summarize`) | 23.73 s | **9.89 s** | Accurate 60-word log summary; **viable when warm** |
| **Maia** (`review`) | `Qwen3.5-2B-Q4_K_M` (`maia review`) | 20.49 s | 2.09 s | **Missed hardcoded secret & debug print**; **not viable for security/bug review** |

`jina-reranker-v3-Q4_K_M.gguf` was also tested under `llama-server --reranking` and returned default pooling warnings (`pooling_type [-1]`) with inverted scores because its listwise projector is not handled by standard `llama-server` reranking; it was replaced with `bge-reranker-v2-m3-Q4_K_M.gguf` and removed.
