# Local model benchmarks

## Helios comparison

On 22 December 2026 I tested Qwen3.5 4B and 9B on [Helios](../devices/helios/README.md). Circe generated 57 tokens per second. Phaethon generated 23 at the same context size. I kept a 16,384 token window and Q8 cache for both assistants.

### Server measurements

I used the [Windows CUDA build of llama.cpp b13597](../setup/helios.md), Q4_K_M text weights, Flash Attention, one request at a time and thinking off. I left CPU scheduling to the runtime. I did not record power mode, so I will repeat the measurements under a fixed power plan before comparing devices.

| Model | Context | Cache | Startup in seconds | Prompt tokens/s | Output tokens/s | GPU memory change in MiB | Tool request in ms |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| Circe 4B | 16,384 | F16 | 8.02 | 2,573 | 57 | 3,357 | 536 |
| Circe 4B | 16,384 | Q8 | 6.19 | 2,563 | 57 | 3,171 | 542 |
| Phaethon 9B | 16,384 | F16 | 16.76 | 1,002 | 21 | 4,663 | 1,489 |
| Phaethon 9B | 16,384 | Q8 | 14.56 | 1,115 | 23 | 4,749 | 1,346 |
| Phaethon 9B | 8,192 | Q8 | 14.51 | 1,185 | 24 | 4,717 | 1,268 |

- Startup covers one launch per setting until the server passed a health check. The operating system could cache files between launches.
- Prompt and output rates are medians of three runs with 652 input tokens and 128 output tokens each. I changed the start of the input between runs.
- I sampled GPU memory before launch and after generation with `nvidia-smi`. The difference includes other GPU activity. It does not measure peak usage or show exactly how many layers ran on the CPU.
- Each setting produced ten valid file-read requests for ten synthetic filenames. The last column shows median time to receive a correctly structured request. The test checked the function name and argument. It did not execute the function.

Q8 saved 186 MiB on Circe at the same generation speed. Phaethon gained two tokens per second with Q8 at 16K. Halving Phaethon's context gained one more token per second. I kept the larger window for tool definitions and file contents.

### OpenCode tasks

I started a separate OpenCode 2.5.1 process per task and kept the model server running between tasks. Each assistant got eight tasks that required tools and two that required none. The score checks the expected answer and whether the assistant used a tool when required. It does not enforce exact phrasing.

| Assistant | Expected answers | First task with model load | Median of the next nine tasks |
| --- | ---: | ---: | ---: |
| Circe | 10/10 | 11.10 s | 4.90 s |
| Phaethon | 9/10 | 34.16 s | 7.13 s |

Both assistants searched files, checked missing matches and read a short function. I gave Phaethon two debugging tasks in place of two Circe lookups. The task sets differ, so these scores cannot establish which model is better at debugging. The first Phaethon task took six tool calls. The warm medians include OpenCode startup and the failed Phaethon case.

Circe added words to one answer that required digits alone. Phaethon recognized that a function meant to double its input added two instead. In a separate session it proposed a test that accepted the wrong result. A test written that way would pass before anyone fixed the bug.

I added a reminder to check the intended behavior and repeated the failed task. Phaethon still accepted 7 for an input of 5. When I specified that the function must return twice the input, Phaethon correctly identified 10 as the expected result and 7 as the current result. I kept the original score.

### Switching models

I sent the same short arithmetic task through the router three times. The first Circe reply took 6.98 seconds. Switching to Phaethon took 16.98 seconds and switching back took 7.72 seconds. All three replies were correct. These times include loading and generation. I ran the sequence once without OpenCode.

Keep Circe loaded for consecutive searches. Group debugging tasks in one Phaethon session. I tested both assistants on the same two coding tasks below. The [Pan inference comparison](pan.md#server-results) used battery power and a different prompt.

## Web, shell and coding tests

I ran both models on fresh copies of the same small JavaScript project. For the successful tool runs I used temporary profiles. The web profile allowed search for a public query. The local profile allowed the Node version command and edits to the test file. Circe remains read-only in normal use. I kept web access separate from shell and edit permissions.

| Task | Circe | Phaethon |
| --- | ---: | ---: |
| Find the [Python 3.13.0 release date](https://www.python.org/downloads/release/python-3130/) with TinyFish | 10.17 s | 26.00 s |
| Report the installed Node version | 7.19 s | 9.28 s |
| Change one label and preserve the rest of the file | 8.01 s | 14.47 s |
| Fix a value selection bug, first attempt | 4/7 | 4/7 |
| Sum distinct finite numbers, first attempt | 2/6 | 0/6 |
| Repeat both coding tasks with failure details | 11/13 | 13/13 |

Both assistants gave the correct date and an official link. I checked the shell result against Node and compared the edited file with the expected contents. Each time includes OpenCode startup. Phaethon's web request also incurred a model switch. One run per task cannot isolate search latency.

I inspected each edit and ran independent checks outside the assistant session. Both models used a truth check that discarded zero, false and empty strings. Circe also tried to update a constant. Phaethon called an array method on a set. Neither first attempt passed either complete suite.

For one repair attempt I supplied the failing examples and each model's runtime error. Phaethon fixed both functions. Circe fixed the sum but returned undefined instead of null for an empty input and an input with no eligible values. I supplied the feedback myself. These results do not show autonomous debugging.

### Permission checks

OpenCode rejected the unattended web, shell and edit requests that required approval. The denied edit left the file intact. Circe kept requesting search after denial until I stopped the run. A repeat with an explicit instruction to stop on denial made one blocked call. That instruction does not enforce a retry limit. Interactive approval still needs a separate test.

### Phaethon follow-up

The [three-model comparison](phaethon.md) repeats the two coding tasks and adds three new ones. Qwen Q3 was fastest. OxCoder solved the most complete tasks on its first attempt, but it left both failed repairs unchanged.

The [Qwen3.6 35B trial](qwen36.md) used the same five tasks with an 8K context window. It passed all 32 checks and left little free system memory.
