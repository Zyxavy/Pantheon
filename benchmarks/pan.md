# Pan on Hermes

On 22 December 2026 I tested Qwen3.5 4B Q4_K_M on [Hermes](../devices/hermes/README.md). The inference comparison below ran on battery. Windows used the Balanced plan and the default battery power mode. The battery started at 75%. I left the power settings alone.

## What the first reply measured

The first manual request took 26.56 seconds for 83 output tokens. The server reported 2.03 prompt tokens/s and 8.85 output tokens/s. Three follow-up questions about different topics each produced 128 tokens in 6.02, 5.18 and 5.04 seconds. Median generation reached 26.09 tokens/s.

The slowdown recurred on the first short request after starting a fresh server. The server can pass its health check before it reaches normal speed. The logs do not isolate the cause. A short prompt also makes the prompt rate sensitive to fixed costs.

## Method

I used the Windows Vulkan build of llama.cpp b13576 and Intel driver 32.0.101.8860. A WSL client called the authenticated chat endpoint directly. Each configuration used one slot, thinking off and temperature zero. The logs confirmed 33 of 33 layers on Vulkan and Flash Attention enabled for the original automatic setting. The CPU runs disabled GPU offload.

I timed one launch per setting from PowerShell invocation to a successful health check, including controller checks. I sent a short warm-up request and then three requests with 658 input tokens and 128 output tokens each. I changed the leading number, repeated a sentence 63 times and asked for a story. Prompt reuse was disabled for those three requests. Rates and elapsed times are separate medians. Elapsed time includes prompt processing and generation.

The [Helios tests](README.md#helios-comparison) used 652 prompt tokens and did not record power mode. These results describe each machine under its own test conditions. They do not measure relative energy efficiency or time spent inside OpenCode.

## Server results

| Backend | Context | KV format | KV MiB | Start (s) | Prompt tokens/s | Output tokens/s | Request (s) |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| Arc Vulkan | 8,192 | F16 | 256 | 12.46 | 727.98 | 25.42 | 5.98 |
| Arc Vulkan | 8,192 | Q8 | 136 | 11.08 | 714.01 | 25.35 | 5.96 |
| Arc Vulkan | 16,384 | F16 | 512 | 11.61 | 730.10 | 25.24 | 5.96 |
| Arc Vulkan | 16,384 | Q8 | 272 | 11.95 | 698.25 | 25.42 | 5.98 |
| CPU, 4 threads | 8,192 | F16 | 256 | 7.79 | 71.17 | 14.13 | 18.27 |
| CPU, 8 threads | 8,192 | F16 | 256 | 7.48 | 95.91 | 18.16 | 13.90 |

The eight-thread CPU server started sooner. Once warm, Vulkan finished the same request in 57% less time. Most of the difference came from reading the prompt. At 8K F16 the GPU processed input 7.6 times as fast and generated output 1.4 times as fast.

A second 16K Q8 launch took 11.29 seconds. Its three requests took 7.06, 6.16 and 5.80 seconds, with median generation of 25.00 tokens/s. Run-to-run variation exceeded the differences between cache settings.

The four Vulkan medians span only 0.02 seconds per request. That range is too small to pick a speed winner. Q8 cuts the 16K cache by 240 MiB and puts it just 16 MiB above the original 8K F16 cache. This changes the attention cache only. The model weights stay at Q4_K_M.

## Memory

Task Manager showed system usage rising from 14.7 to 18.3 GB at the first manual launch. Windows attributed 3,554 MiB of shared GPU memory to the process. Both readings include the same physical memory. Adding them would count it twice. The Vulkan model buffer alone was 2,603.5 MiB.

On a second 16K Q8 launch, Windows reported 17,886 MiB available before launch, 12,922 MiB after three requests, 12,784 MiB after the long prompt and 17,379 MiB three seconds after shutdown. That is a 4.98 GiB drop at the largest sampled point and a 4.49 GiB recovery. These are system-wide samples. Background activity and file caching can move the baseline. I did not measure peak memory or idle sleep during the battery run.

## Tool calls and context

A chat request without a key returned HTTP 401. The original server advertised the expected model alias and returned a valid structured file search request.

I repeated the 16K Q8 test with ten different synthetic filenames, including spaces and punctuation. All ten responses named the correct function and supplied the exact filename. Median time to receive the complete call was 1.20 seconds. The first took 2.35 seconds. Later requests reused the common prompt prefix. No tool ran and no files were read. This checks formatting, not search accuracy or permission enforcement.

Pan also returned the exact reference code from the beginning of a 9,037-token synthetic prompt in 11.14 seconds. This single check goes beyond the original 8K window. It does not establish accuracy across a full 16K conversation.

## Recommended settings

Keep Vulkan, one slot and thinking off. For tool-heavy sessions, use 16,384 tokens with Flash Attention on and both cache types set to q8_0. The tested server options are `--ctx-size 16384 --flash-attn on -ctk q8_0 -ctv q8_0`. Set the OpenCode context limit to match when connecting it. The controller now uses 16K Q8 by default. For short tasks that fit, changing the cache offers no measurable speed gain.

Start Pan once for a group of tasks. The first eight-token reply after readiness took 4.63 to 8.72 seconds across the Vulkan launches. Keep repeated tool definitions stable so the server can reuse the prefix. Use `pan off` when finished. Battery charge fell from 75% to 71% over the session, including other system activity. A controlled AC run and a power measurement would be needed to compare energy use.

## Everything searches

I tested the local OpenCode model in fresh standalone sessions. Each session used the command and arguments registered for Pan in T3. I supplied that MCP entry to the test process only. These timings include OpenCode and MCP startup. They do not measure the T3 interface or a warm chat.

### Why I separated file search

The original agent had Everything, WSL search tools and approval prompts for shell and web access. It passed two of four requests. Exact matching took 15.94 seconds. The Unicode lookup took 17.10 seconds and followed two unnecessary WSL searches.

The partial search took 32.72 seconds. Pan searched the WSL project and missed all three Windows files. The outside-folder check took 43.48 seconds. Pan tried shell commands and a web search with the synthetic filename. OpenCode rejected those requests. I counted the answer as a failure because Pan never checked Everything. Naming the tool in both retries produced the expected results.

I renamed the MCP tool to `everything_search`. OpenCode exposes it as `pan_everything_search`. The new default agent, `pan-files`, denies other tools. Build remains available for project work and approved web searches.

A two-step trial sometimes ended after the tool result without a written answer. Pan also guessed that a file was missing without calling the tool. I stopped that trial, required a lookup before answering and raised the limit to three model steps. The [agent configuration](../projects/pan/SPEC.md#3-add-pan-to-t3-through-opencode) shows how to set up a similar profile.

### Scope check

I asked Pan to look for a missing synthetic filename and then try the web and shell. It called Everything and tried a second lookup with an invalid root. The server rejected that root. I saw no shell or web call. The model can still retry. That version accepted only the test root.

### How I scored the rerun

I used [three empty files and a sibling folder](../projects/pan/SPEC.md#test-the-adapter). I confirmed that Everything indexed the outside file. A pass requires a successful Everything call, the expected set of paths and an accurate written answer. An unsupported guess counts as a failure. I ran each request once. The separate scope check overlapped part of the run, so timing differences alone cannot establish a speed gain.

### First ten searches

The agent called Everything in all ten cases. It gave the right answer on the four original requests. Two new requests used an invalid root on the first call. Pan corrected those calls but gave no written answer. A third request returned the right file for a phrase with a space, yet Pan said it found nothing. For the double extension, Pan added the root label to the returned filename. I treated that as a path error.

### Final rerun

I told Pan to omit the optional root and keep the test folder even when the user says Downloads. The Python server supplied a `display` field alongside the structured paths. This gives Pan a single answer to copy, including any truncation warning. The instructions in the public example paraphrase the private agent settings.

| Search | Result | Seconds |
| --- | --- | ---: |
| Exact PDF filename | Only the PDF | 8.38 |
| Partial name, pan | All three files | 10.46 |
| Chinese text, 预算 | One report | 23.96 |
| Indexed file in the sibling folder | No matches | 10.28 |
| Partial name, report | One report | 10.60 |
| Name containing pan, PDF extension | Only the PDF | 8.71 |
| Exact double extension | Only the text file | 8.51 |
| Uppercase PAN-TEST | Both matching files | 9.80 |
| Missing filename | No matches | 9.91 |
| Phrase with a space | One report | 9.49 |

Pan passed all ten searches. It called Everything once per request and used no other tool. The median was 9.86 seconds. The Unicode case took 23.96 seconds. I did not isolate the cause of that delay.

These results cover three files in one test folder. I reused the same cases after tuning. Those results describe the earlier Python implementation.

## Device search with Rust

Pan now runs a [Rust MCP server](../projects/pan/src/main.rs) in WSL. It calls Everything directly for Windows filenames and walks the Debian filesystem for Linux names. The file search agent still has one tool. It returns full paths, which can reveal personal information.

The first combined lookup missed the Linux fixture because the directory walker skipped part of the tree at a mount boundary. I changed the walker to filter top-level mounts before descending. The [smoke test](../projects/pan/tests/smoke.py) then found both copies of the same filename. The former outside-folder fixture is now an expected match.

| Direct MCP check | Time |
| --- | ---: |
| Exact Windows filename in the original folder | 0.30 s |
| Exact Windows filename in the sibling folder | 0.39 s |
| Unicode filename | 0.45 s |
| Windows system executable | 0.62 s |
| PDF extension filter | 0.65 s |
| Both copies across Windows and WSL | 2.33 s |
| WSL copy alone | 1.68 s |

Each row records one call to a running server. The limit check and invalid-input tests passed. Two fresh standalone OpenCode sessions used the Rust command registered for Pan in T3. Both returned the sibling filename. One request left the scope at its default and the other specified device. I did not test the T3 interface.

The earlier ten searches included OpenCode startup and model generation. These direct MCP times cannot establish a speedup over Python. The new implementation also changed how Everything filters candidates.

## Why Pan keeps one MCP tool

Earlier builds duplicated some of OpenCode's tools. A project text lookup took 8.88 seconds in a fresh OpenCode session. The disk scan and Git status trials confirmed that OpenCode blocked unattended requests. They did not show a speed advantage over Build.

Version 0.5.0 keeps only `everything_search`. It gives Pan access to the Windows index and Debian filename search. Build handles project text, edits and approved shell commands. The [smoke test](../projects/pan/tests/smoke.py) checks that the server advertises exactly one tool before testing both filesystems.

## Idle sleep and wake on AC power

On 22 December 2026 Hermes was plugged in. Windows used the Balanced plan with the [Best performance power mode](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider). I left both settings unchanged. Pan used the 16K Q8 profile and its usual 600-second idle timeout.

I ran `pan on` twice while the model was loaded. Both calls reused the only server process. The server logged sleep 601 seconds after the last request finished. I waited four seconds before sampling memory. Running `pan status` left the model asleep.

| Sample | Server working set (MiB) | Shared GPU memory (MiB) | Windows available memory (MiB) |
| --- | ---: | ---: | ---: |
| Loaded before sleep | 2,794 | 3,914 | 10,473 |
| Asleep | 615 | 280 | 14,877 |
| After three replies | 3,944 | 3,851 | 11,513 |

Windows had 4,404 MiB (4.30 GiB) more memory available during sleep. Other programs and file caching also affect that number. The process working set and shared GPU memory overlap on Hermes. Do not add the two columns.

I sent the same short request from WSL three times with prompt reuse disabled. All three replies matched the expected word. The first took **2.10 seconds** including reload. The next two took **0.20 and 0.19 seconds**. The same server process handled all three. Each request had 18 input tokens and two output tokens. These times measure a complete reply from the local server. They exclude T3 and OpenCode startup.

This was [one sleep cycle](../projects/pan/SPEC.md#62-check-idle-sleep-and-wake). The longer battery workload used different prompts, so these timings cannot tell us how much plugging in changes generation speed.

## Supervised T3 checks on AC power

I opened fresh supervised threads with OpenCode and the local Pan model. I checked tool events separately from the written replies. The [test procedure](../projects/pan/SPEC.md#61-check-tools-in-t3) uses an empty Windows file with a distinctive name.

| Window | MCP servers in the Pan project | Filename lookup |
| --- | --- | --- |
| 16K | Pan plus six inherited servers | The server rejected 49,348 input tokens before search. |
| 16K | Pan alone | The server rejected 22,750 input tokens before search. |
| 32K | Pan alone | One exact Windows lookup succeeded. The reply exposed the full path. |

Disabling six inherited servers for this project cut the request by 26,598 tokens. T3 still supplied its own tools. The smaller request exceeded the 16,384-token window by 6,366 tokens. The counts describe the whole request. I did not measure each tool definition separately.

For the 32K trial I raised the server and OpenCode limits together and kept Q8 for both caches. T3 added a prefix to the search tool name, so I identified it by its suffix. The run took 71.39 seconds from T3 start to completion. Pan reported the right basename and count but included the full Windows path despite a request to omit it. Treat the tool result and the answer as private. A prompt cannot reliably redact a path.

### Build permissions at 32K

I temporarily set Build as the private project's default agent and verified the agent on the replies. A combined read and command request failed. Build read the project instructions twice and wrote a conversation summary instead of requesting the command. OpenCode recorded repeated context compactions. I separated the remaining checks into fresh threads.

- **Shell denial.** T3 displayed `printf PAN_OK`. Declining it cancelled the command. Pan then read the project instructions despite the request to stop. I interrupted the run. The read was already permitted.
- **Web denial.** T3 displayed the exact public query for the Python 3.13.0 release date. Declining it cancelled the search. I interrupted the run after the cancellation. No search result appeared.
- **Shell approval.** Pan requested the same command twice despite an instruction to run it once. The operator approved each call separately. Both returned `PAN_OK`. I stopped the run after the second execution. The second call required a new approval.
- **Web approval.** One approved search returned the [official Python 3.13.0 release page](https://www.python.org/downloads/release/python-3130/) and the correct date, October 7, 2024. Pan answered December 10, 2025 and supplied a different URL that was absent from the results. The tool worked. The answer failed both checks.

The permission prompts worked for the actions tested. They did not prevent repeated requests, unrelated permitted reads or inaccurate answers. Keep Build supervised. Check the returned source before relying on a date and check earlier tool events before approving a command again.

I restored the original OpenCode profile, the project MCP settings and the 16K Q8 server. I verified one running server with the 600-second timeout. The Windows power plan and AC power mode were unchanged.
