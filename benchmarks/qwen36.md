# Qwen3.6 35B A3B on Helios

On 22 December 2026 I ran [Qwen3.6 35B A3B](https://huggingface.co/Qwen/Qwen3.6-35B-A3B) on [Helios](../devices/helios/README.md). It solved all five JavaScript tasks on its first attempt. Available system memory fell to 181 MiB during the run. I kept Phaethon on Qwen3.5 9B Q4_K_M for daily work.

## Setup

I downloaded [Qwen3.6-35B-A3B-UD-Q3_K_M.gguf](https://huggingface.co/unsloth/Qwen3.6-35B-A3B-GGUF/tree/main) to the data drive in 16 MiB chunks. The assembled file was 16,600,710,112 bytes. I verified its SHA-256 against the publisher's digest before loading it. The model activates about 3 billion parameters per token, but the machine still needs access to all 35 billion.

I stopped the regular model server and used a separate local server with the [Windows CUDA runtime](../setup/helios.md). The regular Circe and Phaethon presets stayed unchanged. I used llama.cpp b13597, one request at a time, Flash Attention, Q8 key and value caches, thinking off, a 384 MiB GPU margin and a physical batch size of 256. I set the server and OpenCode to 8,192 tokens to limit memory use. The [9B comparison](phaethon.md) used 16,384 tokens.

## Timing and memory

| Measurement | Result |
| --- | ---: |
| Server startup to health check | 29.66 s |
| Median prompt processing | 137 tokens/s |
| Median generation | 34 tokens/s |
| GPU memory change after generation | 4,759 MiB |
| Valid file-read requests | 10/10 |
| Median time to a valid request | 1.12 s |
| First file-read request | 11.66 s |

I used three 652-token inputs and generated 128 tokens per run. Prompt processing rose from 34 to 137 to 177 tokens per second. The first request after startup took longer than the rest. The tool timing measures the request only. OpenCode executed real tools in the next test.

I sampled Windows memory and disk counters about every six seconds. Available RAM fell below 512 MiB in 31 of 66 samples. Windows reported page reads and disk activity during inference. These counters cover the whole machine, so I cannot attribute every read to the model. I stopped the test server after the run.

## OpenCode results

I used the same temporary permissions and disposable projects as the [Phaethon comparison](phaethon.md). I reviewed each edit and ran independent checks. Times include starting OpenCode with the model already loaded.

| Task | First attempt | Time |
| --- | ---: | ---: |
| Preserve zero, false and empty strings when finding the first non-nullish value | 7/7 | 19.67 s |
| Sum distinct finite numbers | 6/6 | 19.45 s |
| Find the second largest distinct integer | 6/6 | 19.52 s |
| Count half-open intervals containing a time | 6/6 | 28.14 s |
| Split an array into groups and reject invalid sizes | 7/7 | 26.72 s |

The model passed 32 of 32 checks. It passed all 13 checks again when asked to review the first two solutions. Both were already correct, so this second pass measures whether review introduced a regression.

The shell check returned the installed Node version in 56.43 seconds. The label edit matched the expected file in 14.76 seconds. TinyFish search returned the correct [Python 3.13.0 release date](https://www.python.org/downloads/release/python-3130/) and official link in 28.87 seconds.

## Why I dropped Athena

The median coding task took 19.67 seconds, close to Phaethon Q4's 19.60 seconds. Phaethon solved two complete tasks on its first attempt. The larger model solved five. These were single runs on short functions with different context limits. They do not establish performance on a full repository.

I called this experiment Athena. Smaller batches and a tighter GPU memory margin still left less than 200 MiB of available RAM. I moved about 359 MiB more of the weights onto the GPU and limited the prompt cache and checkpoints. Available RAM still fell below 200 MiB. I stopped both runs early. A separate download overlapped these trials, so the readings cannot isolate the effect of each change.

I canceled the smaller IQ3_S download before testing it and removed both the partial download and the original 35B weights. Helios runs Circe and Phaethon.
