# Qwen3.6 35B A3B on Helios

On 22 December 2026 I tested [Qwen3.6 35B A3B](https://huggingface.co/Qwen/Qwen3.6-35B-A3B) under the name Athena on [Helios](../devices/helios/README.md). It passed all five JavaScript tasks on the first attempt, but available system RAM dropped to 181 MiB. I removed the weights and kept Phaethon on Qwen3.5 9B Q4_K_M.

## Setup and timing

I downloaded and verified [Qwen3.6-35B-A3B-UD-Q3_K_M.gguf](https://huggingface.co/unsloth/Qwen3.6-35B-A3B-GGUF/tree/main) at 16,600,710,112 bytes. Although only 3B parameters activate per token, the host still maps all 35B weights. I ran a separate Windows CUDA [llama.cpp b13597](../setup/helios.md) server with 8,192 context, Flash Attention, Q8 KV caches, thinking off, one slot, a 384 MiB GPU margin, and physical batch size 256. The [9B comparison](phaethon.md) used 16,384 context.

| Measurement | Result |
| --- | ---: |
| Server startup to health check | 29.66 s |
| Median prompt processing across three 652-token runs | 137 tokens/s |
| Median generation for 128 tokens | 34 tokens/s |
| GPU memory delta after generation | 4,759 MiB |
| Valid file-read tool requests | 10/10 |
| Median tool request time, with first request at 11.66 s | 1.12 s |

Windows memory samples taken every six seconds showed available RAM below 512 MiB in 31 of 66 samples alongside sustained page reads.

## OpenCode results

Using the same five disposable JavaScript projects from the [Phaethon comparison](phaethon.md), Qwen3.6 35B A3B passed 32 of 32 checks on the first attempt with a median task time of 19.67 seconds, matching Phaethon Q4's 19.60 seconds while solving 5 of 5 tasks instead of 2 of 5.

| Task | First attempt | Time |
| --- | ---: | ---: |
| First non-nullish value | 7/7 | 19.67 s |
| Sum distinct finite numbers | 6/6 | 19.45 s |
| Second largest distinct integer | 6/6 | 19.52 s |
| Count half-open intervals | 6/6 | 28.14 s |
| Split array into groups and reject invalid sizes | 7/7 | 26.72 s |

A review pass kept 13 of 13 checks passing with no regressions. The Node version shell check took 56.43 seconds, the label edit took 14.76 seconds, and TinyFish found the [Python 3.13.0 release date](https://www.python.org/downloads/release/python-3130/) in 28.87 seconds.

## Why I dropped Athena

Even after shifting 359 MiB more weights onto the GPU and trimming prompt caches, available RAM stayed under 200 MiB and starved the rest of Windows. I canceled an IQ3_S download, deleted the 35B weights, and kept Helios on Circe and Phaethon.
