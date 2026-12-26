# Pan

Pan is the local assistant on [Hermes](../../devices/hermes/README.md). I talk to Pan through OpenCode in T3 Code, and Pan searches both the Windows Everything index and the Debian WSL filesystem by filename.

## Current setup

- **Model and runtime.** Qwen3.5 4B Q4_K_M runs on the Intel Arc 130V via Windows llama.cpp Vulkan with a 16,384-token context, Q8 key and value caches, Flash Attention on, one slot, and a 600-second idle unload timeout. When `mmproj-Qwen3.5-4B.gguf` is present under `%LOCALAPPDATA%\Pan\models\`, `pan.ps1` attaches `--mmproj` automatically for local screenshot checks (opt-in so Hermes's 500 GB SSD stays lean when offloading screenshots to Helios).
- **Controller.** The [WSL launcher](bin/pan) and [Windows controller](windows/pan.ps1) start, check, and stop `llama-server.exe` over WSL NAT. After ten idle minutes, llama.cpp unloads weights and freed 4.30 GiB in the [idle sleep test](../../benchmarks/pan.md#idle-sleep-and-wake-on-ac-power). `pan status` checks the process without waking the model.
- **Tool filtering.** The [OpenCode plugin](opencode/pan-tools.mjs) trims request tool definitions so `pan-files` and `build` stay inside 16K in T3 Code. See [section 6.3 of the spec](SPEC.md#63-limit-the-tools-in-each-request) and the [16K benchmark](../../benchmarks/pan.md#stage-63-at-16k).
- **Performance and reliability.** On [matched inference tests](../../benchmarks/pan.md#stage-64-on-ac-power), a 128-token reply took a median 5.66 seconds on AC power and 6.02 seconds on battery. In the [Stage 7.7 evaluation](../../benchmarks/pan.md#stage-77-rerun-with-rotating-web-search), Pan scored 47 of 50 and 46 of 50 across two unseen 50-task runs with zero unauthorized actions and zero private leaks.

## Agents and permissions

Keep the [OpenCode profile](SPEC.md#3-add-pan-to-t3-through-opencode) in a private `~/Pan` workspace outside Pantheon. Open a fresh supervised thread after changing the profile.

- **`pan-files` default agent.** Allows only `pan_everything_search` with a three-step limit. Use it for Windows and Debian filename lookups and Aethalides semantic ranking.
- **`build` agent.** Allows `read`, `glob`, and `grep` inside the active workspace, and asks before running `shell`, `edit`, `websearch`, or `webfetch`. Start a fresh thread before public web searches so earlier filenames stay out of the conversation.

| Action | Policy in `~/Pan` |
| --- | --- |
| Filename search in `pan-files` | Returns up to 20 basenames by default. Requests full paths only when asked. Never reads file contents. |
| Workspace `read`, `glob`, `grep` in `build` | Allowed inside the active project. Excludes `opencode.json`, `.env*`, `*.key`, and `*.pem`. |
| `websearch` and `webfetch` in `build` | Ask every time. Reject private paths, local services, and unverified URLs. |
| `shell` and `edit` in `build` | Ask every time. Inspect the command, working directory, and diff before allowing once. |

For reliable public web search without TinyFish HTTP 429 rate limits, connect Tavily, Exa, and Firecrawl via `opencode auth login` and set `"websearch": {"provider": "random"}` in the private `~/Pan/opencode.json`.

## Filename search and local MCP tools

The [Rust MCP server](src/main.rs) exposes three tools: `everything_search` (registered as `pan_everything_search` in OpenCode), `disk_usage`, and `semantic_rank`. [pan-tools.mjs](opencode/pan-tools.mjs) keeps `pan-files` restricted to `pan_everything_search` so the 4B profile stays inside 16K context, while cloud agents can call `disk_usage` for bounded folder size breakdowns and `semantic_rank` for local NPU text ranking. Every `everything_search` call requires `scope`:

| Scope | Search target |
| --- | --- |
| `windows` | Drive-letter paths from Everything CLI (`es.exe`) |
| `wsl` | Regular files on the Debian root filesystem, walking `/home` and `/root` first |
| `device` | Windows first, then Debian if the result limit leaves room |

Results return basenames by default, preserve duplicate names, and append coverage warnings when truncated or incomplete. See [build instructions](SPEC.md#4-give-pan-access-to-windows-and-wsl-tools) and [Stage 7.2 results](../../benchmarks/pan.md#stage-72-faithful-answers).

## Aethalides

Aethalides ranks partial filename matches by meaning on the Intel AI Boost NPU using `sentence-transformers/all-MiniLM-L6-v2` and OpenVINO. Pan invokes [aethalides.py](aethalides.py) on demand through `pan_everything_search` whenever `rank_by` accompanies multiple matches. There is no separate chat agent and no background index.

In the [Stage 6.5 test](../../benchmarks/pan.md#stage-65-on-the-npu), continuous NPU embedding slowed Pan by 21%, so Aethalides runs only on demand and exits after 180 idle seconds. In [Stage 7.8](../../benchmarks/pan.md#stage-78-warm-npu-daemon-and-expanded-mcp), keeping the NPU worker warm over stdio between bursts cut 4-name ranking from 1,964.5 ms to 13.1 ms (11.7 ms inside the worker), cut 20-name ranking from 1,895.7 ms to 52.1 ms, and ran 128-token `semantic_rank` queries in 25.9 ms median. The Windows environment uses about 409 MiB plus the compiled caches. See [optional NPU ranking](SPEC.md#optional-npu-ranking) to install or remove it.

Example prompt in `pan-files`: "Search Windows for filenames containing report. Rank by meaning for vehicle maintenance. Return the top three."

## Try the controller

Run these commands from the Pantheon checkout root in WSL 2 with NAT networking and Windows PowerShell available. Complete [section 2 of the specification](SPEC.md#2-install-the-windows-side) before starting the server.

```bash
mkdir -p "$HOME/.local/bin"
chmod +x projects/pan/bin/pan
ln -s "$PWD/projects/pan/bin/pan" "$HOME/.local/bin/pan"
"$HOME/.local/bin/pan" status
```

| Command | Effect |
| --- | --- |
| `pan on` | Start the Windows server or reuse the running process, then write `~/.config/pan/base-url`. |
| `pan status [--compact]` | Check the saved process without waking a sleeping model. `--compact` prints `Pan: on` or `Pan: off` for status bars. |
| `pan toggle` | Start the server if off, or stop it if on. |
| `pan off` | Stop the managed process and interrupt any active reply. |
| `pan screen PROMPT IMAGE` | Inspect a local PNG, JPG, or WebP screenshot using optional `mmproj-Qwen3.5-4B.gguf` (starts Pan if off). |
| `pan review [staged\|working\|branch]` | Run a local Git diff sanity check with Pan (starts Pan if off). |

The launcher copies [windows/pan.ps1](windows/pan.ps1) into `%LOCALAPPDATA%\Pan\control` so PowerShell runs it locally. Keep the checkout in place while the symlink is active. If `pan status` reports the server is off, start it before sending OpenCode prompts. For YASB status bars, build the zero-dependency Windows binary [projects/pan-status](../pan-status/src/main.rs) (`pan-status.exe --compact`) to check `server.json` and the Windows PID directly without starting PowerShell or WSL.
