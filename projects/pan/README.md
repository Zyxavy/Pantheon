# Pan

Pan is the local assistant I run on [Hermes](../../devices/hermes/README.md). I use OpenCode in T3 Code to talk to Pan. Pan searches the Windows index and the Debian filesystem by filename.

## What works today

The [WSL command](bin/pan) and [Windows controller](windows/pan.ps1) manage a Windows llama.cpp process. Qwen3.5 4B runs on the Intel Arc 130V. Pan answered two chat messages in T3 Code with the 16K Q8 profile.

**Supervised T3 tool use is still unreliable.** In the [plugged-in tests](../../benchmarks/pan.md#supervised-t3-checks-on-ac-power), a fresh filename request exceeded 16K even with the six inherited MCP servers disabled. A temporary 32K window let Pan find the file, but it printed a full path I asked it to omit. Keep results private.

## Local chat

Keep the [OpenCode profile](SPEC.md#3-add-pan-to-t3-through-opencode) in a private WSL project outside Pantheon. Run `pan on`, select the Pan project in T3 and check that OpenCode shows `pan-local/pan-qwen` before sending a message. Use `pan off` after the session.

After ten idle minutes Pan unloads the model and keeps the server running. In [one plugged-in test](../../benchmarks/pan.md#idle-sleep-and-wake-on-ac-power), Windows gained 4.30 GiB of available memory. The next short reply took 2.10 seconds. Use `pan status` to check the process without waking the model. Use `pan off` to release the remaining process memory.

When the server was off, the OpenCode CLI waited until the test stopped it after 65 seconds. Check `pan status` before retrying.

## Choose an agent

OpenCode defaults to `pan-files` in the private Pan project. In T3, check which agent the thread selected. Use a fresh supervised thread after changing the profile.

- Choose `pan-files` for Windows and WSL filenames. Its OpenCode profile allows only `pan_everything_search`. T3 adds session permissions and prefixes tool names. Check the actual tool list. Its three-step limit leaves room for a reply after the lookup.
- Choose Build for WSL project work, commands and public web searches. Start a separate conversation before switching to web search so earlier file results stay out of the new conversation.

The [routing tests](../../benchmarks/pan.md#everything-searches) explain why these permissions differ.

## Tool access

The [private profile example](SPEC.md#3-add-pan-to-t3-through-opencode) uses OpenCode 2 permissions. Open a fresh supervised thread after changing it. Check the tools in that thread before using private data.

| Action | What OpenCode permits in Build unless specified |
| --- | --- |
| Find names, search text, read files | Pan can use glob, grep and read in its project. The profile denies external directories by default. |
| Search the web | Review the exact query before OpenCode sends it to TinyFish. |
| Fetch a page | Review the URL separately. Reject private addresses and local services. |
| Run commands or edit files | Inspect the command or diff and approve once. A shell command can access files outside the project or send data over the network. |
| Everything in pan-files | The Rust server returns up to 20 full paths. It never reads the matching files. |

Keep secrets out of the workspace. The read exclusions cover some filenames. They cannot prevent every tool from seeing sensitive text. Review inherited plugins and T3 connectors separately. A model's description of its abilities is unreliable.

### What I checked

- OpenCode ran glob and read on a test document. Pan found the file but returned two words when I asked for four. Grep also ran successfully.
- OpenCode rejected unattended search and shell requests. Pan retried a blocked command. Stop the run if it repeats a denied request.
- In a disposable profile I allowed web search alone. TinyFish returned results and Pan cited [Python 3.13.0](https://www.python.org/downloads/release/python-3130/) with the correct date, October 7, 2024. The everyday profile still asks first. In the later T3 trial, the search returned the correct source but Pan gave the wrong date and URL.
- In [supervised T3 tests](../../benchmarks/pan.md#build-permissions-at-32k), declining a shell command or web query cancelled that call. Pan continued with an allowed read after the shell denial. In a separate trial it requested the same command twice and needed two approvals. Check for duplicate requests before approving. Edits and page fetching remain untested.

### Everything in T3

The [Rust MCP server](src/main.rs) exposes one tool, `everything_search`. OpenCode calls it `pan_everything_search`. Choose `pan-files` in a fresh supervised thread. Ask for an exact filename such as `notepad.exe` and check the tool event for the scope and paths.

| Scope | Where Pan looks |
| --- | --- |
| `device` | Windows first, then Debian if the result limit leaves room |
| `windows` | Drive-letter paths in the Everything index |
| `wsl` | Regular files on the Debian root filesystem |

The default is `device`. Request `wsl` for a broad search that fills the result list with Windows files. The search covers names, not contents. Windows indexing and Linux permissions affect coverage. Full paths can reveal usernames and private projects. Keep the conversation private.

See the [build instructions](SPEC.md#4-give-pan-access-to-windows-and-wsl-tools) and [device search results](../../benchmarks/pan.md#device-search-with-rust).

## Project work in Build

Use [OpenCode tools](https://opencode.ai/docs/tools/) for project tasks. Ask Build to locate files with `glob`, find a symbol with `grep` or read the lines around a match. For Git status and disk usage, check the proposed shell command before approving it.

Pan opens in a private workspace. A command run there will not automatically inspect Pantheon. Check the working directory in the approval prompt. See the [project examples](SPEC.md#project-work-in-build).

## Can the NPU help?

Pan uses the Intel Arc GPU through Vulkan. The [llama.cpp OpenVINO backend](https://github.com/ggml-org/llama.cpp/blob/master/docs/backend/OPENVINO.md) rejects a combined GPU and NPU device list. It also lacks Q8 KV caching on the NPU.

A separate [OpenVINO workload](https://docs.openvino.ai/2025/openvino-workflow/running-inference/optimize-inference/optimizing-latency.html) could rank search results on the NPU while the GPU generates replies. That would require a compatible model, an NPU runtime and a way to route ranking requests. Exact filename lookups already use an index or filesystem search. They need no neural model.

Before keeping a second model, compare search accuracy, total response time, shared memory and energy per completed task. No NPU runtime or second model was installed for these tests.

## Try the controller

Use a WSL 2 terminal with Windows PowerShell available and WSL in its default network address translation mode. Run these commands at the root of your Pantheon checkout. The link command leaves any existing `pan` command in place.

```bash
mkdir -p "$HOME/.local/bin"
chmod +x projects/pan/bin/pan
ln -s "$PWD/projects/pan/bin/pan" "$HOME/.local/bin/pan"
"$HOME/.local/bin/pan" status
```

If `~/.local/bin` is on your path, you can run `pan` in any directory. Follow [section 2 of the specification](SPEC.md#2-install-the-windows-side) to install the Windows runtime, download the model, and create a private key before starting the server.

| Command | Effect |
| --- | --- |
| `pan on` | Starts the server or reuses the current process. |
| `pan status` | Checks the process without waking the model. |
| `pan toggle` | Starts the server if it is off and stops it if it is on. |
| `pan off` | Stops the managed process and interrupts any active reply. |

The controller copies its PowerShell script into `%LOCALAPPDATA%\\Pan\\control`. Keep the checkout in place while you use the link. The controller does not download models or install a startup service.
