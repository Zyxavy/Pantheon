# Setting up Circe and Phaethon on Windows

I used [Helios](../devices/helios/README.md) for this setup. The goal was to search a project and diagnose small bugs in OpenCode without sending the project to a remote model. I kept the larger implementation work in Codex, Gemini and other OpenCode sessions.

## Where the files go

Pick a directory on a data drive outside the checkout. The examples call it `$ModelRoot`. I put both GGUF files there and used these subdirectories.

| Directory | Contents |
| --- | --- |
| `runtime` | The Windows CUDA build of llama.cpp, its DLLs and benchmark utilities |
| `tmp` | Download chunks, temporary files and caches |
| `state` | Private OpenCode data, configuration, cache and the local server key |
| `fixture` | A disposable project with a text file and a short JavaScript function |

I reused the installed OpenCode and Node.js executables. I set the temporary directories, CUDA cache and OpenCode data directories for the launcher process. This keeps the test separate from my usual OpenCode sessions. Windows and the graphics driver still control their own system files.

## Downloads and verification

1. Get the Windows x64 CUDA 12.4 build and matching CUDA runtime archive from [llama.cpp b13597](https://github.com/ggml-org/llama.cpp/releases/tag/b13597). Extract both into the same directory. Check that `llama-server.exe --list-devices` lists the NVIDIA GPU.
2. Download the text weights named `Qwen3.5-4B-Q4_K_M.gguf` and `Qwen3.5-9B-Q4_K_M.gguf` from the [4B](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/tree/main) and [9B](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/tree/main) file lists. Neither assistant needs a vision projector.
3. Compare each file's SHA-256 from PowerShell's `Get-FileHash` with the publisher's digest. GitHub lists the digest for each release asset. Hugging Face lists the SHA-256 for each large file.

The first transfers stalled at different rates. I kept the partial files when I paused the downloads to compare runtimes. On resuming, I requested the missing bytes in 16 MiB chunks, checked their lengths and joined them in order. I verified the complete files before use. Anyone with a stable connection can download each file in one pass.

## Serving both models

I used the [llama.cpp router](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md) because it can serve both GGUF files with one installation. Each model has a named preset. The router listens on loopback and reads its key from a private file. Keep that key and the OpenCode configuration outside the repository.

| Setting | Reason |
| --- | --- |
| `--models-max 1` | The files alone total 8.42 GB. The laptop has 6 GB of dedicated graphics memory. |
| `--parallel 1` | One active request gets the context window. |
| `--flash-attn on` | Both cache tests use the same attention implementation. |
| `--fit-target 384` | Ask llama.cpp to leave a 384 MiB margin when it chooses GPU placement. |
| `--reasoning off` | Keep the initial comparisons consistent and limit delays on short lookups. |

A model's file size does not tell us how much memory it needs. Windows, inference buffers and the cache also use GPU memory. Check the server's layer placement and [measure the effect](../benchmarks/README.md#helios-comparison) before changing the model.

I used a separate server for the [35B trial](../benchmarks/qwen36.md). Its 8K context and smaller physical batch applied only to that test. I retired the test setup after two more runs left too little RAM for other applications.

## OpenCode

I registered a local OpenAI-compatible provider with two model IDs, `circe` and `phaethon`. Each launcher selects its own primary agent. Its small helper model matches the main model so a title request does not cause a model swap. I restricted provider access to the local provider and set the reply limit to 2,048 tokens.

OpenCode 2.5.1 accepts model and agent flags for `opencode run`. The interactive command uses a different set of flags. I set the defaults in separate private configuration files and used `--standalone` to keep the test sessions separate. I checked that `opencode models` listed both models before running any tasks.

The launchers start with web search off. The optional web profile selects TinyFish and asks before sending a query. Keep private names, code and file contents out of searches. Both assistants used TinyFish successfully in [separate test profiles](../benchmarks/README.md#web-shell-and-coding-tests). OpenCode refuses requests that require a prompt in unattended sessions.

## Running and stopping

I installed the [Windows controller](../devices/helios/bin/control.ps1) and its [Circe](../devices/helios/bin/circe.cmd) and [Phaethon](../devices/helios/bin/phaethon.cmd) commands in the model directory under `bin`. The controller starts one model directly. Starting either assistant stops the other one first. Switching interrupts an active reply. If the new server fails to start, both assistants stay off.

| Circe | Phaethon | Effect |
| --- | --- | --- |
| `circe on` | `phaethon on` | Load the Q4 model and wait for the server, or reuse the running process. |
| `circe status` | `phaethon status` | Check the saved process identity without sending a request. |
| `circe toggle` | `phaethon toggle` | Start the named server if it is off or stop it if it is on. |
| `circe off` | `phaethon off` | Stop only the named server. This interrupts an active reply. |

To install elsewhere, set `$ModelRoot` to the directory containing the weights. Run these commands from the checkout root. They add the commands to the current terminal. Add the same bin directory to your user Path to keep them available in new terminals.

```powershell
$bin = Join-Path $ModelRoot 'bin'
New-Item -ItemType Directory -Path $bin -Force | Out-Null
Copy-Item -Path devices/helios/bin/control.ps1, devices/helios/bin/circe.cmd, devices/helios/bin/phaethon.cmd -Destination $bin
$env:Path += ";$bin"
circe status
```

The controller expects `runtime/llama-server.exe`, the Q4 files from the download section, a private key in `state/secret` and private `circe.json` and `phaethon.json` files at the model root. Each profile supplies its loopback URL through `providers.helios.settings.baseURL`. I first tried the host name localhost. Windows chose IPv6 while OpenCode used IPv4, so the health check timed out. The controller now uses the profile host for both startup and the health check.

Start the matching OpenCode profile after the server is ready. The commands manage the server only. State and logs stay under `state`. The controller checks the process ID, start time, executable and command line before shutdown. It leaves other listeners alone.

### Optional foreground router

For automatic switching, turn off the managed server first. The separate foreground router loads a model on demand. Stop the router before returning to the controller. The status commands only report processes the controller started.

The following commands describe my local launchers. The scripts and their private configuration live outside this checkout. Set `$ModelRoot` to the installation directory and `$Project` to a disposable project for the first run.

```powershell
# First terminal
& "$ModelRoot\server.ps1"

# Second terminal, one assistant at a time
& "$ModelRoot\assistant.ps1" circe -Project $Project
& "$ModelRoot\assistant.ps1" phaethon -Project $Project
```

Exit the assistant before switching. Stop the foreground server with Ctrl+C to release the loaded model. No login service is required.

## What to test next

- Check the web permission prompt with a public query. Deny it once and confirm that no search runs before allowing a second attempt.
- Repeat the shell and edit checks interactively. The unattended tests covered explicit permission and rejection only.
- Compare [ExLlamaV3](https://github.com/turboderp-org/exllamav3) on Circe only if local inference accounts for most of the wait. It needs a separate model format for the EXL3 comparison.
- Repeat the [Phaethon model comparison](../benchmarks/phaethon.md) on larger projects. Keep the context and permissions fixed and time the full repair, including verification.
