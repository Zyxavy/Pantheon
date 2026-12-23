# Phaethon model comparison

On 22 December 2026 I compared three 9B models on [Helios](../devices/helios/README.md) across five JavaScript coding tasks, tool calls, and one repair pass. Qwen3.5 9B Q3_K_M finished fastest, OxCoder 9B solved the most tasks on the first attempt, and every model failed at least two tasks.

## Setup and server timing

I tested [Qwen3.5 9B Q3_K_M](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/tree/main) and [OxCoder 9B Q4_K_M](https://huggingface.co/mradermacher/OxCoder-9B-GGUF/tree/main) against the baseline Qwen3.5 9B Q4_K_M after SHA-256 verification. All three ran on Windows CUDA [llama.cpp b13597](../setup/helios.md) with Flash Attention, 16,384 context, Q8 KV caches, thinking off, one slot, and the same OpenCode 2.5.1 Phaethon profile.

| Model | File size | Startup | Prompt tokens/s | Output tokens/s | GPU memory delta | Median tool request |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Qwen Q4_K_M | 5.68 GB | 15.07 s | 1,007 | 22 | 4,749 MiB | 1.39 s |
| Qwen Q3_K_M | 4.67 GB | 11.41 s | 1,565 | 40 | 4,609 MiB | 0.76 s |
| OxCoder Q4_K_M | 5.63 GB | 15.05 s | 1,096 | 22 | 4,699 MiB | 1.40 s |

All three passed 10 of 10 structured file-read requests under the [Helios timing procedure](README.md#server-measurements). Concurrent downloads overlapped the first two startups.

## Coding, tools, and repair results

Each model received a fresh project copy and independent Node.js verification on a warm server.

| JavaScript task | Qwen Q4 | Qwen Q3 | OxCoder Q4 |
| --- | ---: | ---: | ---: |
| First value other than null or undefined | 4/7 | 4/7 | 5/7 |
| Sum distinct finite numbers | 0/6 | 2/6 | 0/6 |
| Second largest distinct integer | 6/6 | 5/6 | 6/6 |
| Count half-open intervals | 6/6 | 6/6 | 6/6 |
| Split array into groups and reject invalid sizes | 6/7 | 7/7 | 7/7 |
| Total checks passed | 22/32 | 24/32 | 24/32 |
| Complete tasks | 2/5 | 2/5 | 3/5 |
| Median time per task | 19.60 s | 16.18 s | 18.36 s |

All three passed the permitted Node version shell check and single-label edit. Qwen Q3 took 11.53 seconds and OxCoder took 12.74 seconds to find the [Python 3.13.0 release date](https://www.python.org/downloads/release/python-3130/) via TinyFish; Qwen Q4 passed in the [earlier test](README.md#web-shell-and-coding-tests).

On one repair pass with behavior examples and no exact runtime errors, Qwen Q4 and Qwen Q3 both passed 13 of 13 checks on the first two tasks. OxCoder judged its broken files correct and left them unchanged at 5 of 13 checks.

## Decision

Phaethon stays on Qwen3.5 9B Q4_K_M for weight precision, and I deleted both alternative GGUF files. Q3 ran 1.8 times faster and cut median task time by 3.42 seconds, while OxCoder missed repairs. Before changing defaults later, repeat the test on larger multi-file bugs with real test output.
