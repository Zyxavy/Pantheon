# Phaethon model comparison

On 22 December 2026 I compared three 9B models on [Helios](../devices/helios/README.md). Qwen Q3 finished the five coding tasks fastest. OxCoder passed the most complete tasks on its first attempt. Each model failed at least two tasks.

## Files and settings

I downloaded [Qwen3.5 9B Q3_K_M](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/tree/main) and [OxCoder 9B Q4_K_M](https://huggingface.co/mradermacher/OxCoder-9B-GGUF/tree/main) to the data drive. I used the [same download and verification procedure](../setup/helios.md) as the original installation. Both SHA-256 digests matched the publishers' values. I reran the existing Qwen Q4 model as a baseline.

Each run used llama.cpp b13597 on Windows with CUDA, Flash Attention, a 16,384 token window, Q8 key and value caches, thinking off and one request at a time. I loaded one model directly into a local test server. OpenCode 2.5.1 used the same Phaethon profile for all three models. I left the regular router presets unchanged.

| Model | File size | Startup | Prompt tokens/s | Output tokens/s | GPU memory change | Median tool request |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Qwen Q4_K_M | 5.68 GB | 15.07 s | 1,007 | 22 | 4,749 MiB | 1.39 s |
| Qwen Q3_K_M | 4.67 GB | 11.41 s | 1,565 | 40 | 4,609 MiB | 0.76 s |
| OxCoder Q4_K_M | 5.63 GB | 15.05 s | 1,096 | 22 | 4,699 MiB | 1.40 s |

All three produced ten valid file-read requests out of ten. I used the [original timing procedure](README.md#server-measurements). Startup covers one launch per model. Memory is the change between two samples. The first two runs overlapped with downloads, so disk activity could have affected startup.

## First attempts

I gave each model a fresh copy of each file. The editor could change the target file. I reviewed the output and ran separate Node.js checks. A complete task required every check to pass. I timed the OpenCode process with the server already running. The times include incorrect solutions.

| JavaScript task | Qwen Q4 | Qwen Q3 | OxCoder Q4 |
| --- | ---: | ---: | ---: |
| Find the first value other than null or undefined | 4/7 | 4/7 | 5/7 |
| Sum distinct finite numbers | 0/6 | 2/6 | 0/6 |
| Find the second largest distinct integer | 6/6 | 5/6 | 6/6 |
| Count intervals that include the start and exclude the end | 6/6 | 6/6 | 6/6 |
| Split an array into groups and reject invalid sizes | 6/7 | 7/7 | 7/7 |
| Checks passed | 22/32 | 24/32 | 24/32 |
| Complete tasks | 2/5 | 2/5 | 3/5 |
| Median time per task | 19.60 s | 16.18 s | 18.36 s |

Qwen Q4 accepted a negative group size. Its loop stepped away from the exit condition, so I limited the group checks to 30 milliseconds each. Qwen Q3 returned null when the second largest integer was zero. OxCoder returned undefined when no eligible value existed. Both Q4 models called `reduce` on a JavaScript set. Qwen Q3 called a nonexistent `Number.isInfinity` method.

## Tool use and repairs

Each model ran the permitted Node version check and made the exact one-label edit. I used separate temporary profiles for local tools and public web search. I kept the source files, model outputs and session data outside Pantheon.

Both new models used TinyFish to find the [Python 3.13.0 release date](https://www.python.org/downloads/release/python-3130/). Qwen Q3 took 11.53 seconds and OxCoder took 12.74 seconds. Both cited the official page and gave the correct date. OxCoder added an announcement date without a supporting citation. Stock Q4 passed the [earlier search test](README.md#web-shell-and-coding-tests). I did not repeat that search for stock Q4 here.

I copied each first attempt for the first two tasks into a fresh project. I supplied examples of the required behavior and asked each model to check its JavaScript methods. I did not supply the exact runtime errors. Qwen Q4 and Q3 both passed all 13 checks after one repair attempt. OxCoder read both files, judged them correct and left them unchanged. It passed 5 of 13 checks.

## Decision

Phaethon stays on Q4 for weight precision. I removed the Q3 and OxCoder weights after testing and kept the results. Q3 generated 40 tokens per second and matched Qwen Q4 on the repair pass. Its median task took 3.42 seconds less than Q4. OxCoder handled all three new tasks but overlooked two broken implementations even after feedback.

This trial covers five short JavaScript functions with one attempt per model and task. It does not measure reliability on larger projects. Repeat the comparison with unfamiliar bugs and test output from the project before changing the default. Record how many fixes pass on the first attempt and how long a verified repair takes.
