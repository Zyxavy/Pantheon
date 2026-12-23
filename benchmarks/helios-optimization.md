# Helios local model optimizations

Measured optimization trials for Circe, Phaethon, and Chariot on [Helios](../devices/helios/README.md) using Windows CUDA [llama.cpp b13597](../setup/helios.md) on an NVIDIA GeForce RTX 4050 Laptop GPU (6,141 MiB VRAM). All runs used 16,384 context, Q8 KV caches, Flash Attention on, `--fit-target 384`, `--jinja`, `--reasoning off`, `--cache-prompt --cache-ram 512`, one slot, and temperature zero on AC power.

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
