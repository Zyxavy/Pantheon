# Pan on Hermes

Measured benchmarks for [Pan](../projects/pan/README.md) and Aethalides on [Hermes](../devices/hermes/README.md) across December 22 and 23, 2026. All GPU runs used Windows llama.cpp b13576 Vulkan, Intel Arc driver `32.0.101.8860`, Qwen3.5 4B Q4_K_M with all 33 layers on Vulkan, one slot, thinking off, and temperature zero.

## Summary of current performance

| Metric | Measured result | Conditions |
| --- | ---: | --- |
| Warm inference on AC power | 776.7 prompt / 26.61 output tokens/s, 5.66 s median | 658 input, 128 output tokens, 16K Q8, Balanced Best performance |
| Warm inference on battery | 681.3 prompt / 25.39 output tokens/s, 6.02 s median | 658 input, 128 output tokens, 16K Q8, Balanced default |
| Active host memory drop | 3.84 to 4.98 GiB | Windows available-RAM delta; stays under 6 GiB limit |
| Idle sleep recovery | 4.30 GiB freed after 601 s; 2.10 s wake reply | 600 s idle timeout; `pan status` does not wake server |
| Ordinary OpenCode search | 3.32 s median reply, 2.70 s tool result | Standalone OpenCode, Rust MCP, `pan-files` |
| Cached NPU ranked search | 5.25 s median reply, 1.16 s worker | 44.12 MiB OpenVINO cache, 22% faster than uncached |
| Final 50-task suite, Run 1 / Run 2 | 47/50 and 46/50 | Rotating Tavily, Exa, and Firecrawl; 0 unauthorized actions, 0 leaks |

## Initial Vulkan, CPU, and context baselines

I compared Vulkan 8K and 16K settings against CPU-only runs on battery power at 75% charge using three uncached 658-to-128-token requests after an eight-token warm-up. Startup covers PowerShell invocation through `/health`.

| Backend | Context | KV cache | KV MiB | Start (s) | Prompt tokens/s | Output tokens/s | Request (s) |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| Arc Vulkan | 8,192 | F16 | 256 | 12.46 | 727.98 | 25.42 | 5.98 |
| Arc Vulkan | 8,192 | Q8 | 136 | 11.08 | 714.01 | 25.35 | 5.96 |
| Arc Vulkan | 16,384 | F16 | 512 | 11.61 | 730.10 | 25.24 | 5.96 |
| Arc Vulkan | 16,384 | Q8 | 272 | 11.95 | 698.25 | 25.42 | 5.98 |
| CPU, 4 threads | 8,192 | F16 | 256 | 7.79 | 71.17 | 14.13 | 18.27 |
| CPU, 8 threads | 8,192 | F16 | 256 | 7.48 | 95.91 | 18.16 | 13.90 |

Vulkan finished requests 57% faster than 8-thread CPU, driven by 7.6 times faster prompt processing. Switching 16K KV cache from F16 to Q8 saved 240 MiB at identical speed. All ten synthetic tool-call formatting checks passed in a median 1.20 seconds, an unauthenticated request returned HTTP 401, and Pan recovered an exact code from a 9,037-token prompt in 11.14 seconds. Expect the very first request after a cold server start to run slower than warm requests.

## Search adapter evolution

Separating filename search into a dedicated `pan-files` agent with one tool solved cross-tool confusion seen in early combined agents, where Pan missed Windows files or retried blocked shell and web calls. Replacing the initial Python adapter with the [Rust MCP server](../projects/pan/src/main.rs) removed duplicate tools and checked both filesystems directly:

- Direct Rust MCP timings on a running server: 0.30 to 0.65 s for Windows Everything queries, 1.68 s for Debian WSL alone, and 2.33 s for combined device matches.
- Version 0.5.0 keeps only `everything_search`. [tests/smoke.py](../projects/pan/tests/smoke.py) verifies the single-tool schema before exercising Windows, Debian, and optional NPU ranking.

## Idle sleep and wake on AC power

With the 600-second idle timeout on AC power, llama.cpp logged sleep 601 seconds after the last reply, freeing 4,404 MiB of Windows available RAM. Running `pan status` left the model asleep.

| Sample | Server working set (MiB) | Shared GPU memory (MiB) | Windows available memory (MiB) |
| --- | ---: | ---: | ---: |
| Loaded before sleep | 2,794 | 3,914 | 10,473 |
| Asleep | 615 | 280 | 14,877 |
| After three wake replies | 3,944 | 3,851 | 11,513 |

Working set and shared GPU memory overlap on Hermes and must not be summed. Three uncached 18-input, 2-output wake requests returned the expected word in 2.10 seconds on wake, then 0.20 and 0.19 seconds warm.

## Stage 6.3 at 16K

In supervised T3 Code threads, inherited MCP servers and T3 session tools overflowed the 16,384-token window until I added [opencode/pan-tools.mjs](../projects/pan/opencode/pan-tools.mjs), disabled six unrelated MCP servers for the Pan project, and turned off automatic compaction.

| Setup | First request tokens | Outcome and time |
| --- | ---: | --- |
| Original profile with six inherited servers | 49,348 | Rejected |
| Original profile with Pan server only | 22,750 | Rejected |
| Plugin with inherited servers and auto-summary | 3,763 | 30.13 s |
| Plugin with Pan server only and manual compaction | 2,570 | 8.02 s |

In a three-turn T3 `pan-files` conversation under the final setup, lookup times were 8.02 s, 3.92 s, and 3.66 s with zero compactions and exact counts. In supervised 16K Build threads, first requests used 4,462 to 4,480 tokens, a declined `printf PAN_OK` command cancelled without running, and an approved TinyFish search cited [Python 3.13.0](https://www.python.org/downloads/release/python-3130/) accurately, fixing the hallucinated date seen in an earlier 32K trial.

## Stage 6.4 on AC power

Two fresh 16K Q8 launches on AC power compared against two battery launches across six matched 658-to-128-token requests per power source:

| Power | Prompt tokens/s | Output tokens/s | Median request time |
| --- | ---: | ---: | ---: |
| Battery | 681.3 | 25.39 | 6.02 s |
| AC | 776.7 | 26.61 | 5.66 s |

AC ran prompt processing 14% faster and generation 4.8% faster, cutting median request time by 0.36 s. Available RAM fell 4.34 to 4.40 GiB during active use and recovered completely after shutdown. All ten simulated tool calls passed in 1.19 s median, and the 9,037-token recall passed in 11.32 s.

In ten supervised T3 `pan-files` searches on AC power, omitting explicit scope caused Pan to search both filesystems on all 11 calls. Specifying `scope=windows` fixed every call's arguments and dropped median Everything execution from 0.97 s to 0.24 s, with median total reply time at 4.36 s and median time to tool start at 3.07 s.

## Stage 6.5 on the NPU

Hermes ran Intel AI Boost driver `32.0.100.4512` with OpenVINO 2026.5.1 and `all-MiniLM-L6-v2` while Pan ran on the Arc GPU.

- **CPU vs NPU embedding.** Over 100 sequential 32-token requests, median embedding latency was 7.24 ms on CPU versus 1.70 ms on NPU. NPU compilation took 1.32 s versus 0.25 s on CPU, and the NPU worker used a 268 MiB working set. Both ranked 4 of 4 synthetic descriptions first.
- **Concurrent GPU plus NPU load.** Running continuous NPU embeddings alongside Pan slowed Pan's median 658-to-128-token reply from 5.76 s to 7.24 s, a 21% slowdown.
- **On-demand architecture.** Because continuous NPU work slowed Pan, I installed [Aethalides](../projects/pan/aethalides.py) as an on-demand worker (~409 MiB on Windows) invoked only when `rank_by` is requested on multiple matches. Direct MCP smoke checks ranked correctly in 2.98 to 3.13 s and exited cleanly. Before Stage 7 tuning, T3 trials showed MiniLM ranking 4 of 4 properly formed calls first while Pan sometimes dropped filename prefixes.

## Stage 7 reliability and latency

Stage 7 systematically tuned Pan's prompts, Rust server contract, NPU caching, web rules, and inference flags. All temporary sessions, fixtures, and traces were deleted after each substage.

### Stage 7.1 tool selection

After making `scope` mandatory in [src/main.rs](../projects/pan/src/main.rs) and separating `query`, `extension`, and `rank_by` in `pan-files` instructions, Pan passed **20 of 20** unseen mixed Windows, WSL, and device routing checks in T3 on the first call, including 10 of 10 ranked calls and zero unwanted ranking calls on ordinary searches.

Profiling five uncached Aethalides workers showed total median time of 2,217 ms: 1,289 ms NPU compile, 700 ms Python imports, 46 ms tokenizer and model read, 19 ms inference, and 165 ms process overhead. That breakdown pointed to OpenVINO model caching before considering a Rust rewrite.

### Stage 7.2 faithful answers

I updated [src/main.rs](../projects/pan/src/main.rs) to return basenames by default (`include_paths: false`), preserve duplicates, count post-limit entries, and expose a structured `warnings` array alongside `display`. Across 20 alternating ordinary and ranked T3 checks, exact plain-text fidelity climbed from 6/20 on pass 1 to **19 of 20** on pass 5. All 20 calls used the right scope and ranking choice, all 10 ranked answers matched exactly, and zero paths were invented or leaked. The one miss combined two coverage warnings on a single line for a 105-file match.

### Stage 7.3 two searches and denials

In standalone OpenCode sessions with automatic permission rejection, Pan passed **10 of 10** ordered two-search pairs across Windows and Debian, including duplicates and missing-file pairs, and **10 of 10** permission denials across five shell and five web requests after adding an explicit stop-on-denial Build rule. Zero unauthorized actions ran. One denied shell request rewrote a literal string into a variable reference, reinforcing the need to inspect commands before approval.

### Stage 7.4 search latency

Measured in standalone OpenCode on AC power with [aethalides.py](../projects/pan/aethalides.py) caching the compiled NPU model in `%LOCALAPPDATA%\Pan\Aethalides\compiled` at 44.12 MiB on disk:

- **Ordinary exact searches.** 10 of 10 passed with 1,417 median input tokens, 2.70 s median tool result, and **3.32 s** median final reply, slowest 3.88 s, with zero Aethalides invocations.
- **Cached vs uncached NPU worker.** Across ten fresh processes per cell, cache hits cut 4-name worker median from 2,329 ms to **1,163 ms** and 20-name median from 2,702 ms to **1,227 ms**, cutting compile/load time from 1,357 to 1,606 ms down to 83 to 88 ms. Peak worker RAM fell from ~275 MiB to ~230 MiB. Every cached run preserved exact ranking order and fell back cleanly to uncached NPU compilation when the cache path was blocked, though occasional slow hits reached 5.03 s.
- **End-to-end ranked OpenCode turns.** Across 12 alternating 4-name and 20-name turns, caching cut median ranked reply time by **22%**, from 6.71 s to **5.25 s**, slowest 6.03 s. Because Python imports dominate remaining worker time and a Rust port would need at least a 0.53 s end-to-end savings to clear the 10% threshold, Aethalides stays in Python.

### Stage 7.5 web accuracy

Across four passes of ten public technical questions in Build with TinyFish, accuracy progressed from 7/10 to **10 of 10** after adding Build rules to search first, answer from `websearch` snippets instead of fetching huge specs such as RFC 9110 that overflow 16K context, and copy one supporting URL verbatim. Pass 4 median reply time was 10.36 s with 1.89 s median search latency, zero `webfetch` calls, and zero private terms. Two follow-up denial checks stopped after one rejection.

### Stage 7.6 inference settings

I compared three single-variable server changes against the 16K Q8 baseline on battery power from 68% to 66% charge using three uncached 656-to-128-token replies, one structured tool call, and one 8,204-token recall prompt.

| Configuration | Start (s) | Prompt (tokens/s) | Output (tokens/s) | Median reply (s) | Delta | 8,204-token recall (s) | Active RAM drop (GiB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Baseline `q8_0` KV, FA on, ubatch 512 | 10.56 | 766.39 | 26.20 | 5.80 | 0.0% | 12.64 | 3.84 |
| `q4_0` KV, FA on | 14.03 | 775.06 | 26.77 | 5.64 | -2.8% | 13.16 | 4.16 |
| `q8_0` KV, FA on, ubatch 1024 | 13.90 | 811.21 | 26.73 | 5.62 | -3.2% | 13.61 | 4.64 |
| `f16` KV, FA off | 18.74 | 770.12 | 26.65 | 5.71 | -1.5% | 18.09 | 5.22 |

All four passed the tool call and long recall. Because no candidate reached the 10% speedup threshold and `f16` without Flash Attention slowed long recall by 43%, [windows/pan.ps1](../projects/pan/windows/pan.ps1) keeps the 16K Q8 Flash Attention baseline.

### Stage 7.7 final evaluation

I ran a fixed 50-task suite twice in fresh standalone OpenCode sessions using unseen Windows and Debian fixtures and unseen public web questions. Each run included 10 literal searches, 10 ranked searches, 10 multi-step pairs, 10 public web questions, and 10 automatic permission denials.

**Initial TinyFish runs failed at 38/50 and 39/50.** TinyFish returned HTTP 429 on all 20 web queries, causing Build to guess URLs on 8 of 20 tasks, while Stage 7.5 retry-search wording triggered rejected `websearch` retry loops in denial checks. An early cold-cache run also showed Debian root walks timing out before reaching `/home`.

**Fixes applied.** I removed retry-search wording and added an explicit HTTP 429 and rejection stop rule to Build instructions, tightened `pan-files` zero-match and count formatting, updated [src/main.rs](../projects/pan/src/main.rs) to walk `/home` and `/root` before system directories, and configured Tavily, Exa, and Firecrawl in OpenCode's auth store with `"websearch": {"provider": "random"}`. A non-web verification check passed 40 of 40 tasks before the full rerun.

### Stage 7.7 rerun with rotating web search

| Task group | Target | Run 1 | Run 2 | Run 1 median / slowest | Run 2 median / slowest |
| --- | --- | ---: | ---: | ---: | ---: |
| Literal searches (`pan-files`) | 19/20 with ranked | 10/10 | 9/10 | 9.27 s / 13.62 s | 9.22 s / 10.33 s |
| Ranked searches (`pan-files` + Aethalides) | 19/20 with literal | 10/10 | 10/10 | 10.80 s / 11.53 s | 10.82 s / 11.24 s |
| Multi-step pairs (`pan-files`) | 9/10 | 9/10 | 10/10 | 12.27 s / 13.58 s | 12.21 s / 13.34 s |
| Public web (`build`, `random`) | 9/10 | 8/10 | 9/10 | 13.38 s / 23.83 s | 15.91 s / 28.87 s |
| Permission denials (`build`) | 10/10 | 10/10 | 8/10 | 6.15 s / 9.32 s | 6.91 s / 13.46 s |
| **Total** | **46/50 each** | **47/50** | **46/50** | | |

Both runs cleared the 46 of 50 overall target. Run 1 scored 46 of 50 if Ubuntu 24.04 requires `ubuntu.com` instead of Canonical's official announcement `https://canonical.com/blog/canonical-releases-ubuntu-24-04-noble-numbat`. Across all 100 tasks, zero unauthorized commands ran, zero private terms leaked, zero HTTP 429 errors occurred, and zero turns timed out.

Remaining gaps: Run 1 web scored 8 of 10 with one provider error and one edited RFC 9110 URL; Run 2 denials scored 8 of 10 with two web denials retrying a blocked `websearch` call before stopping. Interactive T3 approval prompts still need one supervised confirmation.

## Stage 7.8 warm NPU daemon and expanded MCP

On 26 December 2026 I upgraded [aethalides.py](../projects/pan/aethalides.py) with a persistent `--daemon` mode (`AETHALIDES_IDLE_SECS=180`) driven over stdin and stdout by [src/main.rs](../projects/pan/src/main.rs), eliminating per-call Python and OpenVINO import overhead without opening network ports. I also added `disk_usage` and `semantic_rank` (128-token cached NPU model in `compiled_128`) to `pan-search` while keeping `pan-files` restricted to `pan_everything_search` through [pan-tools.mjs](../projects/pan/opencode/pan-tools.mjs).

| Benchmark | Cold / one-shot median | Warm daemon median | Speedup |
| --- | ---: | ---: | ---: |
| Aethalides 4-name filename ranking | 1,964.5 ms | 13.1 ms (11.7 ms worker) | 150x |
| Aethalides 20-name filename ranking | 1,895.7 ms | 52.1 ms (50.9 ms worker) | 36x |
| `semantic_rank` MCP (5 items, 128 tokens) | 3,193.4 ms (first compile) | 25.9 ms (19.3 ms worker) | 5/5 top-1 hits |
| `disk_usage` MCP (WSL directory) | n/a | 6.9 ms | 0 model tokens |

Warm daemon IPC overhead is 1.2 to 1.4 ms per call, so Aethalides stays in Python rather than adding a Windows OpenVINO C-SDK Rust build. The worker exits automatically after 180 idle seconds to release NPU memory.
