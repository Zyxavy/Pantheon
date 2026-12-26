# Helios local model optimizations

Measured optimization trials for Circe, Phaethon, and Chariot on [Helios](../devices/helios/README.md) using Windows CUDA [llama.cpp b13597](../setup/helios.md) on an NVIDIA GeForce RTX 4050 Laptop GPU (6,141 MiB VRAM). Stages 1 through 4 used 16,384 context, Q8 KV caches, Flash Attention on, `--fit-target 384`, `--jinja`, `--reasoning off`, `--cache-prompt --cache-ram 512`, one slot, and temperature zero on AC power.

## Stage 1: Phaethon quantization comparison

On 23 December 2026 I compared [Qwen3.5-9B-UD-Q3_K_XL.gguf](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/blob/main/Qwen3.5-9B-UD-Q3_K_XL.gguf) and [Qwen3.5-9B-IQ4_XS.gguf](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/blob/main/Qwen3.5-9B-IQ4_XS.gguf) against the baseline [Qwen3.5-9B-Q4_K_M.gguf](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/blob/main/Qwen3.5-9B-Q4_K_M.gguf) after publisher SHA-256 verification. Each candidate ran the same automated suite: three uncached 652-to-128-token replies, one 8K-token needle recall, ten structured file-read tool calls, five JavaScript coding tasks (32 total assertions), and three standalone OpenCode permission-denial checks with [helios-tools.mjs](../devices/helios/opencode/helios-tools.mjs).

| Metric | `Q4_K_M` (Baseline) | `UD-Q3_K_XL` | `IQ4_XS` (Adopted) | `IQ4_XS` vs `Q4_K_M` |
| --- | ---: | ---: | ---: | ---: |
| File size | 5.68 GB | 5.05 GB | 5.17 GB | -0.51 GB |
| Startup | 13.67 s | 14.11 s | 13.52 s | -0.15 s |
| VRAM used / free | 4,743 / 1,179 MiB | 4,713 / 1,209 MiB | 4,709 / 1,213 MiB | -34 MiB |
| Prompt speed | 1,045.9 tok/s | 1,358.3 tok/s | 1,433.9 tok/s | +37.1% |
| Decode speed | 22.67 tok/s | 32.94 tok/s | 30.25 tok/s | +33.4% |
| 652-to-128 median reply | 6.25 s | 4.39 s | 4.38 s | -29.9% |
| 8K needle recall | PASS (6.10 s) | PASS (4.87 s) | PASS (4.60 s) | -24.6% |
| Structured tool calls | 10/10 (1,449 ms) | 10/10 (965 ms) | 10/10 (1,075 ms) | -25.8% |
| 5-task JS coding suite | 32/32 (5/5), 3.37 s | 32/32 (5/5), 2.09 s | 32/32 (5/5), 2.27 s | -32.6% |
| OpenCode permission denials | 2/3 | 0/3 | 3/3 | +1/3 |

### Findings and decision

- **Adopt `Qwen3.5-9B-IQ4_XS.gguf` for Phaethon.** It raised prompt speed by 37.1% and decode speed by 33.4%, cut median reply time by 29.9%, passed 10 of 10 tool calls and 32 of 32 coding assertions, and was the only candidate to pass all 3 of 3 OpenCode permission-denial checks (stopping after one rejected shell call with `Denied`).
- **Reject `Qwen3.5-9B-UD-Q3_K_XL.gguf`.** Although it reached 32.94 tokens/s decode and passed all coding and tool-call checks, it failed 3 of 3 OpenCode permission-denial checks by retrying rejected shell calls and replying in prose instead of stopping.
- **Cleanup.** Deleted the unused `Q4_K_M` and `UD-Q3_K_XL` GGUF files from `$ModelRoot` and updated [control.ps1](../devices/helios/bin/control.ps1) to load `Qwen3.5-9B-IQ4_XS.gguf`.

## Stage 2: Zero-VRAM speculative decoding (`ngram-mod`)

On 23 December 2026 I compared the baseline server flags against adding `--spec-type ngram-mod` on both Circe (`Qwen3.5-4B-Q4_K_M`) and Phaethon (`Qwen3.5-9B-IQ4_XS`). Each configuration ran three five-prompt workloads: research citation summaries, failure-log diagnoses, and targeted JavaScript function edits.

| Assistant | Workload | Baseline median | `ngram-mod` median | Latency delta | Baseline pass | `ngram-mod` pass |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Circe 4B | Research citations | 1,844 ms (56.77 tok/s) | 1,841 ms (56.66 tok/s) | -0.2% | 5/5 | 5/5 |
| Circe 4B | Failure-log diagnosis | 1,830 ms (56.00 tok/s) | 1,807 ms (56.95 tok/s) | -1.3% | 5/5 | 5/5 |
| Circe 4B | Targeted code edits | 1,427 ms (56.89 tok/s) | 1,267 ms (66.98 tok/s) | -11.2% | 4/5 | 4/5 |
| Phaethon 9B | Research citations | 2,780 ms (31.37 tok/s) | 2,781 ms (31.30 tok/s) | +0.0% | 5/5 | 5/5 |
| Phaethon 9B | Failure-log diagnosis | 2,852 ms (31.43 tok/s) | 2,852 ms (31.37 tok/s) | 0.0% | 5/5 | 5/5 |
| Phaethon 9B | Targeted code edits | 2,672 ms (31.49 tok/s) | 2,299 ms (31.43 tok/s) | -14.0% | 4/5 | 3/5 |

### Findings and decision

- **Reject `--spec-type ngram-mod`.** The flag improved latency by more than 10% only on targeted code edits (-11.2% on Circe and -14.0% on Phaethon). On research summaries and failure-log diagnoses, median latency stayed within 1.3% of baseline.
- **Quality regression on Phaethon.** Phaethon dropped from 4 of 5 to 3 of 5 passing code edits with `ngram-mod` enabled, failing the zero-regression gate.
- **No controller change.** [control.ps1](../devices/helios/bin/control.ps1) keeps speculative decoding disabled.

## Stage 3: Bounded thinking (`--reasoning-budget`) on Phaethon

On 23 December 2026 I compared `--reasoning off` against `--reasoning on --reasoning-budget 256` and `--reasoning-budget 512` on Phaethon (`Qwen3.5-9B-IQ4_XS`). Each setting ran five subtle JavaScript bug-fix tasks (requiring 100% assertion pass per task) and five multi-file root-cause diagnosis prompts.

| Setting | Bug-fix pass | Root-cause diagnosis | Total pass | Bug-fix median | Diagnosis median | Overall median | Median output tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `--reasoning off` (Kept) | 3/5 | 5/5 | 8/10 | 6.73 s | 2.39 s | 4.64 s | 143 |
| `--reasoning-budget 256` | 2/5 | 5/5 | 7/10 | 14.94 s | 10.60 s | 11.63 s | 364 |
| `--reasoning-budget 512` | 2/5 | 5/5 | 7/10 | 28.11 s | 18.44 s | 21.46 s | 674 |

### Findings and decision

- **Keep `--reasoning off` for Phaethon.** Both bounded budgets cut total accuracy from 8 of 10 to 7 of 10 while multiplying median latency by 2.5 times at 256 tokens and 4.6 times at 512 tokens.
- **Root-cause diagnosis already saturated.** Phaethon passed 5 of 5 root-cause prompts with thinking off in a median 2.39 seconds.
- **No controller or Chariot change.** [control.ps1](../devices/helios/bin/control.ps1) keeps `--reasoning off` for both Circe and Phaethon, and Chariot does not add a `--think` flag.

## Stage 4: Local screenshot inspection on Circe (`mmproj`)

On 23 December 2026 I added [mmproj-BF16.gguf](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/blob/main/mmproj-BF16.gguf) (`675.6 MB`) to Circe as `$ModelRoot\mmproj-Qwen3.5-4B.gguf` after SHA-256 verification. [control.ps1](../devices/helios/bin/control.ps1) passes `--mmproj` to Circe automatically when the file exists and never attaches a projector to Phaethon 9B. [run.cjs](../devices/helios/chariot/run.cjs) adds `chariot screen "question" [image]` to capture a connected Android device via `adb exec-out screencap -p` or inspect a local PNG, JPG, or WebP screenshot, deleting its temporary copy under `$ModelRoot\tmp\` after each call.

| Metric | Circe text-only baseline | Circe with `mmproj-BF16` | Delta |
| --- | ---: | ---: | ---: |
| Startup | 6.19 s | 10.34 s | +4.15 s |
| VRAM used / free | 3,171 / ~2,750 MiB | 4,057 / 1,865 MiB | +886 MiB |
| Text prompt speed | 2,563 tok/s | 2,343.9 tok/s | -8.5% |
| Text decode speed | 57.00 tok/s | 56.09 tok/s | -1.6% |
| 5 synthetic mobile UI screens | n/a | 5/5 accurate, 3.31 s median (2.96 to 3.55 s) | New capability |
| ADB zero-device guard | n/a | Exit 2 with clear message | Verified |
| Leftover temp screenshots | n/a | 0 files | Verified |

### Findings and decision

- **Adopt `mmproj-BF16.gguf` for Circe and `chariot screen`.** Circe stays inside 6 GB VRAM with 1,865 MiB free, keeps text-only decode within 1.6% of baseline (56.09 vs 57.00 tok/s), and answered all five UI screenshot checks (home dashboard, HTTP 503 error dialog, empty list, session-expired login modal, and 98% storage warning banner) accurately in a median 3.31 seconds.
- **Physical Android capture verified.** On 26 December 2026 a live `chariot screen` check captured a connected Android device over `adb exec-out screencap -p`, cold-started Circe with `mmproj-Qwen3.5-4B.gguf`, returned a clean response in 20.79 seconds (exit 0), and left zero temporary files under `$ModelRoot\tmp\`.

## Stage 5 CPU search

We tested [Rust search in Chariot](../setup/chariot.md#search-a-large-repository) on a private project with 1,699 tracked files. The tool indexed 1,098 source and Markdown files. We chose ten Kotlin implementation files and wrote one question per file before ranking. A hit means the target file appeared in the first five results. The questions came from source inspection, so this trial measures known targets. It does not establish recall on unseen projects.

| Search method | Top five hits | Median query time |
| --- | ---: | ---: |
| Literal Git search for the whole question | 0/10 | 153 ms |
| BM25 with split identifiers | 4/10 | 353 ms |
| BM25 plus Qwen3 embeddings | 10/10 | 2,370 ms |

The hybrid search ranked eight targets first. The other two ranked second and fourth. Literal search had a disadvantage because we supplied whole questions. A developer who knows the symbol can search for it directly. We scored files only. We did not measure answer quality or cloud token savings.

The first prototype took 182 seconds to embed the outlines. A separate pass took 3.28 seconds to build the searchable snapshot with those embeddings in place. The embedding server reached about 1.18 GiB of peak working memory. GPU samples showed 0 MiB before and during indexing. The search tool uses CPU inference with GPU offload disabled.

Each timed hybrid query started a fresh server against the existing index. The main runtime took 3.65 seconds at the median. A separate folder with just the CPU libraries brought the median below the three-second target. All ten queries finished in 2.14 to 2.74 seconds. One check through the installed Chariot command took 2.61 seconds and returned the expected file first.

Keep hybrid search optional. Use it when you know the behavior and need to locate its implementation. The index stores file outlines for embeddings, so a change inside a function can affect keyword ranking without changing its embedding.

## Stage 5.2: Warm CPU daemon, chunk localization, and new local workloads

On 23 December 2026 I upgraded [Chariot Search](../projects/chariot-search/src/main.rs) with a detached warm CPU embedding server (`127.0.0.1:18090`, `--sleep-idle-seconds 600`, Bearer secret from `$ModelRoot\state\secret`) and compared two chunking designs on the same 1,699-file project and ten questions.

| Chariot Search variant | Top-5 hits (Top-1) | Median query time | Index build | Top-5 chunk vs full-file size | GPU VRAM |
| --- | ---: | ---: | ---: | ---: | ---: |
| Cold file outlines (Stage 5 baseline) | 10/10 (8/10) | 2,370 ms | 182 s (1,098 outlines) | 0% saved (whole file) | 0 MiB |
| Warm chunk-body embeddings (rejected) | 6/10 (4/10) | 442 ms | 560 s (2,162 chunks) | 62.3% smaller | 0 MiB |
| Warm file outlines + chunk localization (Adopted) | 10/10 (8/10) | 379 ms (357 to 501 ms) | 182 s (reuses outlines) | 60.7% smaller (187.9 KB vs 477.9 KB) | 0 MiB |

Embedding raw chunk prefixes regressed recall to 6 of 10 because file headers and import blocks crowded out declarations. Keeping file-level outline retrieval while localizing each top-8 hit to its best 50-to-100-line structural chunk preserved 10 of 10 recall (8 ranked first), cut warm median latency by 84% (2,370 ms to 379 ms), and reduced returned text volume by 60.7% compared with reading full files.

### Local voice, OCR, diff review, and logcat verification

| Command | Local model and compute | Measured result |
| --- | --- | --- |
| `chariot voice` (default) | `whisper-cli.exe` + `ggml-base.en-q5_1.bin` (57 MB, CPU) | 1.49 s on a synthesized 12-word prompt, verbatim transcript, 0 MiB VRAM |
| `chariot voice --accurate` | `whisper-cli.exe` + `ggml-large-v3-turbo-q5_0.bin` (547.4 MB, CPU) | 36.23 s on the same clip, verbatim transcript, 0 MiB VRAM |
| `chariot ocr` | `llama-mtmd-cli.exe` + `GLM-OCR-Q8_0.gguf` + `mmproj-GLM-OCR-Q8_0.gguf` | 26.69 s cold on a synthetic table page, verbatim Markdown table output |
| `chariot review` | Phaethon (`Qwen3.5-9B-IQ4_XS`) | Verified live on working Git diff with stat header and bounded excerpt |
| `chariot logcat --file` | Log deduplicator + Phaethon (`Qwen3.5-9B-IQ4_XS`) | Reduced 7 raw lines to 3 unique crash lines and identified the null reference root cause |
