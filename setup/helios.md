# Setting up Circe and Phaethon on Windows

This guide documents how I run Circe and Phaethon locally on [Helios](../devices/helios/README.md) with llama.cpp and OpenCode 2.5.1, keeping project code off remote models while reserving larger implementation work for Codex, Antigravity, or cloud OpenCode sessions.

## Directory layout

Choose a directory on a data drive outside this checkout, called `$ModelRoot` below. Place both GGUF files in `$ModelRoot` alongside these folders.

| Directory | Contents |
| --- | --- |
| `runtime` | Windows CUDA build of llama.cpp, its DLLs, and benchmark tools |
| `bin` | Installed `control.ps1`, `circe.cmd`, and `phaethon.cmd` launchers |
| `state` | Private OpenCode data, local server key, process state, and server logs |
| `tmp` | Download chunks, temporary files, and caches |
| `fixture` | Disposable test project |

Setting process-scoped temp, CUDA cache, and OpenCode data directories isolates local assistant runs from everyday OpenCode sessions.

## Downloads and verification

1. Download the Windows x64 CUDA 12.4 build and matching CUDA runtime archive from [llama.cpp b13597](https://github.com/ggml-org/llama.cpp/releases/tag/b13597). Extract both into `$ModelRoot\runtime` and confirm `llama-server.exe --list-devices` lists the NVIDIA GPU.
2. Download `Qwen3.5-4B-Q4_K_M.gguf` and optional `mmproj-BF16.gguf` (saved as `mmproj-Qwen3.5-4B.gguf` for `chariot screen`) from [Qwen3.5 4B GGUF](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/tree/main), plus `Qwen3.5-9B-IQ4_XS.gguf` from [Qwen3.5 9B GGUF](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/tree/main). Do not attach a vision projector to Phaethon 9B on 6 GB VRAM.
3. Verify each archive and GGUF with PowerShell `Get-FileHash` against the publisher SHA-256 digest. If a transfer stalls, resume in 16 MiB chunks and verify the assembled digest before use.

## Server and OpenCode settings

Both assistants share the [Windows CUDA build](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md) on loopback with a private API key stored outside this repository.

| Setting | Reason |
| --- | --- |
| One loaded model at a time | Both GGUFs total 7.91 GB while the laptop has 6 GB of VRAM. |
| `--parallel 1` | Give the active request the full 16,384-token window. |
| `--flash-attn on` with Q8 KV caches | Lower memory use at the same or higher speed in the [Helios benchmarks](../benchmarks/README.md#helios-comparison). |
| `--fit-target 384` | Ask llama.cpp to leave a 384 MiB GPU margin during layer placement. |
| `--jinja` and `--reasoning off` | Enable tool-call templates, limit latency on short lookups, and keep runs consistent. |
| `--cache-prompt --cache-ram 512` | Reuse system-prompt KV caches across repeated requests without exceeding 512 MiB of cache RAM. |
| `--sleep-idle-seconds 600` | Unload weights after ten idle minutes while keeping the listener ready to wake on the next request. |

In OpenCode 2.5.1, register one local OpenAI-compatible provider named `helios` with models `circe` and `phaethon`, and restrict provider access to `helios`. Match `small_model`, `agents.title.model`, and `agents.compaction.model` to the active model so helper calls do not swap weights. Turn off automatic compaction with `"compaction": {"auto": false}`, cap reply length at 2,048 tokens, and cap agent steps (`6` for Circe, `8` for Phaethon) to prevent retry loops.

Add two rules to each agent's `system` field (adapted from [Pan on Hermes](../projects/pan/SPEC.md)):

- **Stop on denial.** End the turn immediately if a tool permission is rejected and reply only `Denied` without retrying or calling another tool.
- **Snippet-first web search.** In web profiles, start with `websearch`, answer from snippets instead of fetching long pages that overflow the 16K window, copy one supporting URL verbatim, and stop immediately if `websearch` returns HTTP 429.

Keep web search off by default. For steady web lookups, configure Tavily, Exa, and Firecrawl via `opencode auth login` and set `"websearch": {"provider": "random"}` in the web profiles. TinyFish works without an API key for light testing, though repeated queries hit HTTP 429. Use `--standalone` when running isolated test sessions.

### Filter OpenCode tool schemas

Unfiltered T3 Code session tools and inherited MCP servers can push a 16K request over its context limit. Install [helios-tools.mjs](../devices/helios/opencode/helios-tools.mjs) into `$ModelRoot\.opencode\plugins\helios-tools.js` after running its unit tests.

```powershell
node --test devices\helios\tests\helios-tools.test.mjs
New-Item -ItemType Directory -Force -Path "$ModelRoot\.opencode\plugins" | Out-Null
Copy-Item -Path devices\helios\opencode\helios-tools.mjs -Destination "$ModelRoot\.opencode\plugins\helios-tools.js" -Force
```

For `helios/circe` and `helios/phaethon`, the plugin filters `context`, `compaction`, and `generate` hooks without granting permissions:

- `circe` keeps only `read`, `glob`, `grep`, `websearch`, and `webfetch`.
- `phaethon` and `build` keep only OpenCode native file, shell, and web tools.
- Helper and unknown agents on Helios models receive zero tools. Other providers and models stay untouched.

## Running and stopping

Install the [Windows controller](../devices/helios/bin/control.ps1) with [circe.cmd](../devices/helios/bin/circe.cmd) and [phaethon.cmd](../devices/helios/bin/phaethon.cmd) into `$ModelRoot\bin` from the checkout root, then add `$ModelRoot\bin` to your user Path.

```powershell
$bin = Join-Path $ModelRoot 'bin'
New-Item -ItemType Directory -Path $bin -Force | Out-Null
Copy-Item -Path devices/helios/bin/control.ps1, devices/helios/bin/circe.cmd, devices/helios/bin/phaethon.cmd -Destination $bin
$env:Path += ";$bin"
circe status
```

| Circe | Phaethon | Effect |
| --- | --- | --- |
| `circe on` | `phaethon on` | Start the Q4 model server after stopping the other assistant, or reuse the running process. |
| `circe status` | `phaethon status` | Check the saved process identity without sending a request. |
| `circe toggle` | `phaethon toggle` | Start the named server if off, or stop it if on. |
| `circe off` | `phaethon off` | Stop only the named server and interrupt any active reply. |

The controller expects `runtime\llama-server.exe`, both Q4 GGUFs, `state\secret`, and private `circe.json` and `phaethon.json` profiles at `$ModelRoot`. Each profile provides an IPv4 loopback `providers.helios.settings.baseURL` because `localhost` resolved to IPv6 in PowerShell while OpenCode used IPv4. Before stopping a process, the controller verifies its PID, start time, executable path, and command line so other listeners remain untouched.

### Optional foreground router

For on-demand switching with llama.cpp router mode, stop any controller-managed server first, then run your local `$ModelRoot\server.ps1` and `$ModelRoot\assistant.ps1` scripts outside the checkout. Stop the foreground server with Ctrl+C before returning to `circe` or `phaethon`.

## Next checks

- Confirm interactive approval and denial prompts for web search, shell commands, and edits.
- Compare [ExLlamaV3](https://github.com/turboderp-org/exllamav3) on Circe only if model generation accounts for most of the wait time.
- Repeat the [Phaethon model comparison](../benchmarks/phaethon.md) on larger projects with fixed permissions and timed end-to-end repairs.
