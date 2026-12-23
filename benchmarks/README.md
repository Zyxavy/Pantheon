# Local model benchmarks

This index covers [Helios](../devices/helios/README.md) model evaluations. For Hermes benchmarks covering Pan and Aethalides, see [benchmarks/pan.md](pan.md).
The [warehouse benchmark](economy.md) measures how much Astra uses when it delegates a larger investigation to Nemotron Lightning.

The [test runner comparison](test-runners.md) checks whether four workflows can execute the same Astra scripts and report the failures.

The [T3 Code comparison](t3-code.md) tests how HY4 Flash and Astra use both local assistants. [Parcel Ledger](parcel-ledger.md) tests the same workflows on a multi-file CLI. The measurements below cover the individual models.

## Helios comparison

On 22 December 2026 I tested Qwen3.5 4B as Circe and Qwen3.5 9B as Phaethon on [Helios](../devices/helios/README.md). Circe generated 57 tokens per second and Phaethon generated 23 at 16,384 tokens with Q8 KV caches.

### Server measurements

I used the [Windows CUDA build of llama.cpp b13597](../setup/helios.md), Q4_K_M text weights, Flash Attention, one request at a time, and thinking off. Power mode was not recorded, so cross-device comparisons need a fixed power plan.

| Model | Context | Cache | Startup (s) | Prompt tokens/s | Output tokens/s | GPU memory delta (MiB) | Tool request (ms) |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| Circe 4B | 16,384 | F16 | 8.02 | 2,573 | 57 | 3,357 | 536 |
| Circe 4B | 16,384 | Q8 | 6.19 | 2,563 | 57 | 3,171 | 542 |
| Phaethon 9B | 16,384 | F16 | 16.76 | 1,002 | 21 | 4,663 | 1,489 |
| Phaethon 9B | 16,384 | Q8 | 14.56 | 1,115 | 23 | 4,749 | 1,346 |
| Phaethon 9B | 8,192 | Q8 | 14.51 | 1,185 | 24 | 4,717 | 1,268 |

Prompt and output rates are medians of three runs with 652 input tokens and 128 output tokens. GPU memory deltas use before-launch and after-generation `nvidia-smi` samples and do not capture peaks. Tool request time is the median across ten synthetic file-read calls checked for syntax only.

Q8 saved 186 MiB on Circe at unchanged speed and gained 2 tokens per second on Phaethon at 16K. Halving Phaethon's context gained only 1 token per second, so both assistants keep 16,384 tokens with Q8 caches.

### OpenCode tasks and switching

Using OpenCode 2.5.1 with a warm server, each assistant ran ten isolated tasks, eight needing tools and two needing none:

| Assistant | Expected answers | First task with load | Median of next nine tasks |
| --- | ---: | ---: | ---: |
| Circe | 10/10 | 11.10 s | 4.90 s |
| Phaethon | 9/10 | 34.16 s | 7.13 s |

Phaethon received two debugging tasks in place of two Circe lookups, so the scores are not directly comparable. Phaethon failed one test-writing task until I stated the expected output explicitly. In a router switching check without OpenCode, the first Circe reply took 6.98 seconds, switching to Phaethon took 16.98 seconds, and switching back took 7.72 seconds. Group searches in Circe and debugging work in Phaethon to avoid swaps. See [Pan on AC and battery](pan.md#stage-64-on-ac-power) for Hermes timings.

## Web, shell and coding tests

Both models ran on fresh copies of a small JavaScript project using temporary profiles that separated public web access from local shell and edit permissions. Circe stays read-only in daily use.

| Task | Circe | Phaethon |
| --- | ---: | ---: |
| Find the [Python 3.13.0 release date](https://www.python.org/downloads/release/python-3130/) with TinyFish | 10.17 s | 26.00 s |
| Report the installed Node version | 7.19 s | 9.28 s |
| Change one label and preserve the rest of the file | 8.01 s | 14.47 s |
| Fix a value selection bug, first attempt | 4/7 | 4/7 |
| Sum distinct finite numbers, first attempt | 2/6 | 0/6 |
| Repeat both coding tasks with supplied failure details | 11/13 | 13/13 |

Both models passed the web, shell, and label-edit checks. Neither solved either JavaScript bug on the first attempt, both discarding zero, false, and empty strings. After I supplied the failing cases and runtime errors, Phaethon passed 13 of 13 checks and Circe passed 11 of 13.

Unattended permission rejections blocked web, shell, and edit requests cleanly, though Circe retried a denied web search until stopped. Adding a stop-on-denial instruction reduced it to one blocked call. Interactive T3 approval prompts still need a separate check.

## Follow-up trials on Helios

- [Helios optimization trials](helios-optimization.md): Stage 1 adopted `Qwen3.5-9B-IQ4_XS.gguf` for Phaethon (+33.4% decode speed, 3/3 OpenCode permission denials); Stage 2 rejected `--spec-type ngram-mod`; Stage 3 rejected `--reasoning-budget 256` and `512`; Stage 4 adopted `mmproj-BF16.gguf` on Circe and `chariot screen` (5/5 UI checks in 3.31 s median, 1,865 MiB VRAM free); Stage 5 added Rust CPU search, then upgraded it to a warm daemon with chunk localization (10/10 top-5 hits, 379 ms warm median, 60.7% smaller reads) alongside local voice, OCR, diff review, and logcat commands.
- [Phaethon 9B model comparison](phaethon.md): Qwen3.5 9B Q3_K_M ran fastest at 40 tokens/s, OxCoder 9B solved 3 of 5 first attempts but ignored repair feedback, and Phaethon kept Qwen3.5 9B Q4_K_M before the Stage 1 `IQ4_XS` upgrade.
- [Qwen3.6 35B A3B trial](qwen36.md): Solved all 5 JavaScript tasks on the first attempt at 8K context, but left only 181 MiB of free RAM, so I dropped it.
