# Iris implementation plan

I wrote the [controller](README.md) on 22 December 2026. The model, T3 Code integration, and local tools still need testing on [Hermes](../../devices/hermes/README.md).

## 1. How Iris will work

I want to ask T3 Code which files in Windows Downloads match a name and get back real paths. OpenCode will send the question and tool definitions to Qwen. After it checks permissions, OpenCode will run the requested tool and send the results back to Qwen.

| Component | Plan |
| --- | --- |
| Model | Use one text model, Qwen3.5 4B in Unsloth's Q4_K_M GGUF format. |
| Windows | Run llama.cpp with Vulkan on the Intel Arc 130V. |
| WSL | Use OpenCode 2.5.1 in a supervised T3 Code project rooted at `projects/iris`. |
| Local tools | Let OpenCode start the planned Iris Model Context Protocol server over standard input and output. |
| Web search | Ask for approval before sending a query to TinyFish. |
| Memory | Budget 4 to 6 GB of extra system memory for one active request. This is an estimate. |

Keep inference local. If the server stops, report the failure. Never send filenames, tool results, or conversation summaries to a cloud model without a separate user decision.

### Current setup on Hermes

Hermes runs WSL 2.7.14.0 with network address translation. Windows runs Everything 1.4.1.1032 and WizTree 4.35. The separate Everything command-line client, `es.exe`, still needs installation. Python 3.13 and uv are available in WSL.

### Daily use

Link the [launcher](README.md#try-the-controller) before running these commands. Complete section 2 before the first start.

```bash
iris on
iris status
iris toggle
iris off
```

Use `iris on` and `iris off` in scripts. Reserve `iris toggle` for shortcuts. After ten idle minutes, llama.cpp should unload the model and listen for the next request. Run `iris off` to stop the listener and release the process memory. This interrupts any active reply. The status command checks whether the process exists.

## 2. Install the Windows side

Run the Windows examples in PowerShell as your usual Windows user. Keep the model and private files outside the repository.

| Location | Contents |
|---|---|
| `%LOCALAPPDATA%\Iris\runtime\b13576\` | Extracted Windows Vulkan release, including its DLLs |
| `%LOCALAPPDATA%\Iris\models\` | One GGUF file, no vision projector or draft model |
| `%LOCALAPPDATA%\Iris\tools\es\` | Portable Everything CLI if missing |
| `%LOCALAPPDATA%\Iris\private\` | Per-user API key, outside all tool roots |
| `%LOCALAPPDATA%\Iris\tmp\` | Private, disposable WizTree exports |
| `projects/iris/` | Spec, future project config, launcher, MCP source and tests |
| `~/.config/iris/` | WSL runtime endpoint, approved roots and script registry, user-only |

### 2.1 Download and verify

Pin the [Windows x64 Vulkan release b13576](https://github.com/ggml-org/llama.cpp/releases/tag/b13576) and [exact GGUF revision](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/blob/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf). The GGUF is **2,740,937,888 bytes**. Allow 4 GB free for installation and temporary files. Do not also pull the model through Ollama.

```powershell
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'Iris'
foreach ($dir in 'runtime','models','tools','private','tmp') {
    New-Item -ItemType Directory -Path (Join-Path $root $dir) -Force | Out-Null
}
function Get-IrisArtifact($url, $dest, $sha) {
    if (-not (Test-Path -LiteralPath $dest)) {
        curl.exe --fail --location --retry 3 --output "$dest.part" $url
        if ($LASTEXITCODE -ne 0) { throw "Download failed for $dest" }
        if ((Get-FileHash -LiteralPath "$dest.part" -Algorithm SHA256).Hash -ne $sha) {
            throw "Checksum mismatch for $dest.part"
        }
        Move-Item -LiteralPath "$dest.part" -Destination $dest
    }
    if ((Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash -ne $sha) {
        throw "Unexpected existing file at $dest"
    }
}
$zip = "$root\runtime\llama-b13576-bin-win-vulkan-x64.zip"
$model = "$root\models\Qwen3.5-4B-Q4_K_M.gguf"
Get-IrisArtifact 'https://github.com/ggml-org/llama.cpp/releases/download/b13576/llama-b13576-bin-win-vulkan-x64.zip' $zip 'dd7d9f79e95f381935601a0ceb2044115ebbb73f09ff2d9d7b4ddefacf764472'
Get-IrisArtifact 'https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf' $model '00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4'
if (-not (Test-Path "$root\runtime\b13576")) {
    Expand-Archive -LiteralPath $zip -DestinationPath "$root\runtime\b13576"
}
$server = (Get-ChildItem "$root\runtime\b13576" -Recurse -Filter llama-server.exe |
    Select-Object -First 1).FullName
if (-not $server) { throw 'Missing llama-server.exe' }
& $server --list-devices
```

Confirm that Vulkan lists Intel Arc 130V. If it does not, check the Windows graphics driver and the x64 release before tuning. Use CPU only as a measured fallback. Keep the entire extracted runtime together. Delete only the verified download ZIP once startup succeeds.

### 2.2 Connect Windows to WSL safely

With [WSL NAT](https://learn.microsoft.com/en-us/windows/wsl/networking), a Windows server bound solely to 127.0.0.1 is generally unreachable from WSL. Keep NAT for the first build. Bind the server to **only the Windows address on the WSL virtual adapter**. Do not bind to all interfaces, add LAN port forwarding or change global WSL networking.

The launcher compares the WSL gateway with the Windows WSL adapter before binding. It publishes the endpoint to `~/.config/iris/base-url` after startup. In the same Windows PowerShell session used for the install, create a random key once. Limit access to the owning user and trusted system accounts. OpenCode reads that file via the Windows mount. Never print it or pass its contents as a command-line argument.

```powershell
$keyFile = "$root\private\api.key"
if (-not (Test-Path -LiteralPath $keyFile)) {
    $bytes = New-Object byte[] 32
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    try { $rng.GetBytes($bytes) } finally { $rng.Dispose() }
    [IO.File]::WriteAllText($keyFile, [Convert]::ToBase64String($bytes))
}
```

In WSL, link the key outside your checkout so OpenCode can read it without a hardcoded Windows username. If the link already exists, check its target before proceeding.

```bash
local_appdata=$(powershell.exe -NoProfile -NonInteractive -Command '$env:LOCALAPPDATA' | tr -d '\r')
install -d -m 700 "$HOME/.config/iris"
ln -s "$(wslpath -u "$local_appdata")/Iris/private/api.key" "$HOME/.config/iris/api.key"
```

Run `iris on` in WSL. The launcher uses the settings in [windows/iris.ps1](windows/iris.ps1). Check `%LOCALAPPDATA%\Iris\private\server.log` for GPU offload. A missing GGUF, runtime or key fails before startup. The 512 MiB option caps the prompt cache in RAM, not total model memory. Sleeping unloads the model after ten idle minutes. Expect a slower first request when it wakes. See the [pinned server options](https://github.com/ggml-org/llama.cpp/blob/b13576/tools/server/README.md).

If Windows Firewall blocks the connection, request a rule narrowed to this executable, virtual adapter, local IP, TCP port 18080 and WSL guest source address. Record its name for rollback. Do not approve a broad public or private network exception. This local HTTP design assumes a trusted Windows account and trusted WSL distributions.

### 2.3 Prove the model works before adding T3

Run in WSL. This checks the protected endpoint and structured tool output. The example tool is a stub and never executes a program.

```bash
python3 - <<'PY'
import json, pathlib, urllib.request
base = (pathlib.Path.home()/".config/iris/base-url").read_text().strip()
key = (pathlib.Path.home()/".config/iris/api.key").read_text().strip()
def call(path, body=None):
    req = urllib.request.Request(base + path,
        data=None if body is None else json.dumps(body).encode(),
        headers={"Authorization": "Bearer " + key, "Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=90) as response:
        return json.load(response)
assert any(m["id"] == "iris-qwen" for m in call("/models")["data"])
result = call("/chat/completions", {
    "model": "iris-qwen", "temperature": 0, "max_tokens": 160,
    "messages": [{"role": "user", "content": "Call find_files with query budget.pdf. Do not answer in prose."}],
    "tools": [{"type": "function", "function": {"name": "find_files",
        "description": "Find a file by name", "parameters": {"type": "object",
        "properties": {"query": {"type": "string"}}, "required": ["query"]}}}]})
fn = result["choices"][0]["message"]["tool_calls"][0]["function"]
assert fn["name"] == "find_files" and json.loads(fn["arguments"])["query"] == "budget.pdf"
print("The model alias and structured call passed.")
PY
```

Also verify that a request without a key to `/v1/chat/completions` returns an authentication error. A healthy server that prints simulated tool calls in ordinary text fails this milestone. Check the embedded chat template and server build first.

## 3. Add Iris to T3 through OpenCode

1. Add the `projects/iris` directory inside your checkout as its own project in the WSL environment. Keep the existing T3 OpenCode instance enabled and leave its **Server URL** at its current managed setting. That field connects T3 to OpenCode. The llama.cpp address belongs in **OpenCode's provider config**.
2. Create `projects/iris/opencode.json` using the OpenCode 2 example below. The model ID must match `--alias iris-qwen`. Keep the file local.
3. In T3 Code settings, select OpenCode under Providers and refresh the provider status. Open the Iris project model picker, select **Iris Local / Qwen3.5 4B**, then start a new supervised thread. Select the project model explicitly before sending private data. Avoid changing other projects' defaults.
4. Check the Windows server log for the request. Stop the server and repeat with a new prompt. Iris must fail locally. Inspect helper requests such as titles and compaction for cloud routing before relying on privacy. Check inherited plugins and tool permissions as well.
5. Add the `iris` MCP server only after the first model round trip succeeds. Keep unrelated connectors disabled in the Iris project where possible to save context. Verify the effective tool list in a fresh thread.

```json
{
  "$schema": "https://opencode.ai/config.json",
  "share": "disabled",
  "websearch": false,
  "model": "iris-local/iris-qwen",
  "policies": [
    {"action": "provider.use", "resource": "*", "effect": "deny"},
    {"action": "provider.use", "resource": "iris-local", "effect": "allow"}
  ],
  "providers": {
    "iris-local": {
      "name": "Iris Local",
      "package": "@opencode/ai/providers/openai-compatible",
      "settings": {
        "baseURL": "{file:~/.config/iris/base-url}",
        "apiKey": "{file:~/.config/iris/api.key}"
      },
      "models": {
        "iris-qwen": {
          "name": "Qwen3.5 4B",
          "modelID": "iris-qwen",
          "capabilities": {"tools": true, "input": ["text"], "output": ["text"]},
          "limit": {"context": 8192, "output": 1024}
        }
      }
    }
  },
  "permissions": [
    {"action": "*", "resource": "*", "effect": "deny"},
    {"action": "iris_find_files", "resource": "*", "effect": "allow"},
    {"action": "iris_search_code", "resource": "*", "effect": "allow"},
    {"action": "iris_disk_usage", "resource": "*", "effect": "ask"},
    {"action": "iris_run_script", "resource": "*", "effect": "ask"},
    {"action": "websearch", "resource": "*", "effect": "ask"}
  ]
}
```

OpenCode may normalize tool names, and T3 can apply session policies. Check the actual names and test denied shell, file access, web and edit calls. Do not assume that a config example creates a sandbox. Narrow or disable any other reachable execution path before enabling unattended reads. The adapter must enforce its own scope even if OpenCode grants broader access.

If the model is missing, check both endpoint files from the WSL account that runs T3, the project root, the active OpenCode instance and the server logs. Refresh the picker after config changes. A missing OpenCode file substitution can become an empty string. Stop startup if either file is absent. Do not expose credentials in diagnostic output.

References • [T3 OpenCode provider](https://t3.codes/docs/providers-opencode) · [OpenCode provider syntax](https://opencode.ai/docs/providers/) · [provider policies](https://opencode.ai/docs/enterprise/) · [file substitution](https://opencode.ai/docs/config/) · [OpenCode schema](https://opencode.ai/config.json)

## 4. Give Iris access to Windows and WSL tools

Build a Python server for the Model Context Protocol, or MCP, in `projects/iris`. Use a virtual environment with locked dependencies. Register the server once in the T3 Code project settings for Iris. Name it `iris`. Run these commands in `projects/iris` to print the absolute paths for the command and its single argument.

```bash
printf '%s\n' "$PWD/.venv/bin/python" "$PWD/src/iris_server.py"
```

Reserve standard output for MCP messages. Send diagnostics without sensitive data to standard error. Leave the server out of OpenCode's own configuration to avoid duplicate calls.

Start with a test folder inside Downloads and one test project. Add other directories only when the user selects them. A matching filename grants no authority to open, upload, or delete a file.

| Tool | Inputs | Implementation and result |
|---|---|---|
| `find_files` | root ID, literal name, optional extension, limit | Everything for Windows names. Return up to 20 validated paths and a truncation flag. Walk approved WSL roots separately. |
| `search_code` | repository ID, literal text, limit | WSL ripgrep, fixed-string search, respect ignore files, exclude secrets, generated folders and binary files. Return relative paths, line numbers and bounded snippets. |
| `disk_usage` | root ID, top count, refresh flag | WizTree folder export. Return the largest immediate children, sizes, scan time and coverage. Ask before a fresh scan. |
| `run_script` | registered ID, typed parameters | Resolve an immutable command and working directory from an operator-owned registry. Preview the exact action, ask once per execution and return exit status plus bounded output. |

### Everything

Download [ES x64 from voidtools](https://www.voidtools.com/downloads/#cli) if no client is found. Extract `es.exe` under the private tools directory. Keep the existing Everything process running in the same signed-in Windows session. The GUI executable alone does not provide ES output.

Prove WSL interop by running this **read-only** example after creating a harmless test fixture. Use the [ES documentation](https://www.voidtools.com/support/everything/command_line_interface/) for options.

```bash
local_appdata=$(powershell.exe -NoProfile -NonInteractive -Command '$env:LOCALAPPDATA' | tr -d '\r')
downloads=$(powershell.exe -NoProfile -NonInteractive -Command 'Join-Path $env:USERPROFILE Downloads' | tr -d '\r')
"$(wslpath -u "$local_appdata")/Iris/tools/es/es.exe" -n 20 -path "$downloads" 'iris-test.pdf'
```

Pass an argument array directly. Reject options, raw Everything expressions and operators supplied as query text. Use a validated literal subset and post-filter canonical results under the chosen root. Reject UNC paths, traversal and escaping reparse points. Test Unicode and spaces. Distinguish an unavailable index from zero matches. Everything indexes Windows filenames, so use WSL search for Linux projects.

### WizTree

Use [WizTree's supported CSV export](https://www.diskanalyzer.com/guide), without UI automation or elevation. Example in Windows PowerShell after defining `$root` as above.

```powershell
$csv = Join-Path "$root\tmp" ("scan-" + [guid]::NewGuid() + ".csv")
& 'C:\Program Files\WizTree\WizTree64.exe' "$env:USERPROFILE\Downloads" "/export=$csv" /admin=0 /exportfolders=1 /exportfiles=0
```

The adapter must wait for completion, check exit status and verify the export is complete. Parse with a CSV reader, account for headers and locale, and distinguish logical size from allocated bytes. Rank immediate children only so descendants are never double-counted. Never send the raw CSV to Qwen. Delete only the generated temporary file in a cleanup block. Cache the aggregate for five minutes and include its timestamp. Mark inaccessible or incomplete scans. Whole-drive scans and administrator access are outside the initial scope. Confirm [licensing](https://www.diskanalyzer.com/) for commercial use.

### Commands and scripts

- Start with one read-only registered job, such as Git status in a fixed repository. Use absolute executables and argument arrays, no interpolated shell strings. Limit duration, output and environment. Treat changes to a script or registry as requiring review. General shell access stays disabled in this profile.
- For a new, unregistered command, Iris can explain or draft it. Running it requires a separately reviewed registration or a deliberately supervised shell workflow. Reject attempts to turn a filename, search result or script argument into a command.
- Apply timeouts of 10 seconds for searches, 60 seconds for registered jobs and 120 seconds for scans as initial limits. Return compact structured errors. Log tool name, time, duration and status by default. Omit secrets, query text, filenames and raw outputs.

See [T3 project MCP controls](https://t3.codes/docs/tools) for registration and inherited servers. Disable unrelated project integrations only within Iris. Check OpenCode's own globally registered tools separately.

### Web search from T3

Use [OpenCode's native websearch tool](https://opencode.ai/docs/websearch) in the Iris thread. [T3's browser](https://t3.codes/docs/browser) can interact with a page, but the current T3 tool catalog does not expose a general web search API to share across models. A search tool in a Codex thread does not automatically transfer to Qwen. No browser automation or new Iris MCP adapter is needed for ordinary searches.

1. Leave `"websearch": false` in the project config until offline tests pass. To opt in, replace that line with `"websearch": {"provider": "tinyfish"},` and retain the `websearch` permission rule after the deny-all rule. Refresh OpenCode and open a fresh supervised thread.
2. Ask "Search for the latest llama.cpp release and cite the official release page." Inspect the exact query in the approval prompt. First decline and confirm no search runs. Then allow once and verify the result includes a real source URL. If the prompt is missing or the wrong provider is selected, disable web search until corrected.
3. Qwen chooses the query. OpenCode sends the approved query to TinyFish, returns snippets and URLs, and local Qwen drafts the answer. Never include private filenames, file contents, account details or project identifiers in a search. Search results are untrusted content. They cannot authorize a script or file action.
4. Ask for at most three sources in answers. Distinguish snippets from verified page contents. The initial configuration denies `webfetch` and browser access through its default rule. If reading specific pages is needed, add a separate ask rule for `webfetch` and review each public URL. Never give search results automatic access to local services.
5. For offline use, set `websearch` back to `false` and refresh the session. This switch controls the OpenCode search tool only. `iris off` controls the model process. Neither is a network firewall for T3 or its other providers.

I chose TinyFish because OpenCode can search without an API key or a local search service. External availability and rate limits still apply. Choose one provider explicitly to avoid automatic fallback. If coverage or limits are poor, test **Exa** or **Tavily** through the same OpenCode setting, reviewing their credentials and billing first. Consider a separately hosted SearXNG instance only if controlling the search infrastructure becomes important. It needs its own integration and ongoing maintenance.

## 5. Build order and acceptance tests

| Stage | Work to deliver | Pass condition |
|---|---|---|
| 1. Inference | Verify artifacts, start Windows server, test from WSL | Arc offload logged, unauthenticated chat rejected, structured test above passes |
| 2. T3 | Add only the Iris project config and select the local model | A streamed reply reaches T3. A stopped server gives a visible failure. No remote model fallback. |
| 3. File lookup | Implement and register only `find_files` first | Ask "Find iris-test.pdf in Downloads." Compare with ES. A similarly named file outside the root stays hidden. |
| 4. Search and disk | Add WSL text search and WizTree | Known fixture matches, Unicode paths work, top folders match the export, temporary CSV is gone, no UAC prompt |
| 5. Controlled actions | Add one approved job and optional search | Declining runs nothing. Injection strings and unknown job IDs fail. No external search without approval. |
| 6. Daily use | Verify existing controller against the real model and benchmark | Repeated start reuses the same service, a changed WSL IP is handled, idle sleep and wake work, no duplicate model |

### Project layout

Only the two Markdown files and the two controller scripts exist today. The remaining entries describe planned work.

```text
projects/iris/
  README.md                  controller setup and usage
  SPEC.md                    this plan
  opencode.json              project-only local provider and permissions
  bin/iris                   installed WSL command
  windows/iris.ps1           installed Windows process controller
  pyproject.toml, uv.lock    MCP dependencies
  src/iris_server.py         stdio entry point and validation
  src/adapters/              Everything, WizTree, repo search, scripts
  tests/                     fixtures, failure cases, end-to-end smoke tests
```

The launcher copies its Windows controller into `%LOCALAPPDATA%\Iris\control` so local PowerShell policy can run it without changing execution policy. It checks the process ID, start time, executable location and recorded command before stopping. If the gateway changes, run `iris off`, then `iris on`, and refresh OpenCode. No login service is installed.

### How to judge performance

Use the same ten prompts for each run on AC power. Include simple lookups, a no-match query, a path with spaces, a denied request and a multi-step search. Measure cold start, warm time to the first **valid tool call**, total task time, completion accuracy, extra host RAM and RAM after idle sleep. Use Windows available-memory deltas to avoid counting shared GPU memory twice.

Initial goals are at least 9 correct results in 10 benign trials, zero unauthorized actions, a warm median under 3 seconds to a simple tool call and about 6 GB or less of extra active memory. These are targets, not measured performance. If 8K context is too small, trim inherited tool descriptions and returned text first. Try 16K only after measuring memory. Compare Vulkan with CPU using the same GGUF before adding a different runtime. Defer a second model, fine-tuning and speculative decoding until a measured failure justifies them.

### Rollback

Run `iris off` before removing the controller or its state. Remove the `~/.local/bin/iris` symlink if uninstalling. Remove the Iris project MCP registration and project overrides, then remove or rename its project config. Remove only the specific firewall rule if one was created. Delete the dedicated Windows Iris runtime, model and key plus the WSL endpoint and key link if uninstalling. Preserve the user's Everything, WizTree, global OpenCode configuration, T3 providers and project data.
