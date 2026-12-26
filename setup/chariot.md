# Chariot on Helios

Chariot runs a named suite and saves a receipt before any model sees the results. A passing run uses no model tokens. Use the same command from a terminal or a T3 Code agent with shell access on Helios.

## Choose a role

| Task | Owner | Entry point |
| --- | --- | --- |
| File and documentation research | Circe | `chariot research "billing"`, `chariot find "SPEC"`, or `chariot screen "Any error dialog?"` |
| Automated test execution | Chariot scripts | `chariot run smoke` |
| Log interpretation and troubleshooting | Phaethon | `chariot diagnose "build.log"` |
| Status check | Local scripts | `chariot status` or `chariot status --compact` (checks Circe, Phaethon, and embed server without waking models) |
| Large independent investigations | OpenCode, optional | Ask the parent agent to delegate a bounded investigation with a short evidence report. |

The [shared skill](../devices/helios/chariot/SKILL.md) contains these four roles. In a fresh Codex session use `$chariot`. Other providers can load the skill by name or run `chariot skill` to read it. The command also works without skill discovery. Agents need access to the Windows environment where the commands are installed.

## Run a suite

```powershell
chariot list
chariot run smoke
$LASTEXITCODE
chariot run android --no-ai
$LASTEXITCODE
chariot show
```

The smoke suite checks two synthetic examples. The Android suite needs ADB and exactly one authorized device. It checks boot completion and the package, activity and window services. It leaves apps and device settings alone. App testing needs a separate project suite.

| Exit code | Meaning |
| --- | --- |
| 0 | All checks passed. |
| 1 | A check failed or the test runner cancelled a check. |
| 2 | The suite was empty, skipped checks, contained unfinished tests or could not produce a complete report. Invalid commands also return 2. |

Failures take precedence over skips. Node can return 0 when all tests skip. Use the Chariot exit code for automation. The receipt includes the original Node exit code, counts, timing and failure details. The launcher limits a suite to five minutes.

`chariot show` displays the newest receipt for the current project. Older receipts without a project still work by ID. Supply a receipt ID to retrieve a specific run. Use `chariot explain ID` to ask Phaethon about a saved failure without rerunning tests. A model outage leaves the saved result intact. Use `--no-ai` when a failure should stay out of model context.

## Add project suites

Keep one Chariot installation on the machine. Each repository can share small test adapters in `.agents/chariot/suites/`. Keep receipts, logs, models and machine settings outside the checkout.

Start with `chariot list`. Names such as `smoke` and `android` refer to the shared installation. A name such as `project:unit` refers to this checkout. Listing suites never runs them. Read unfamiliar adapters before running them. They have your shell permissions.

If no suite matches, check the project's guide and CI scripts. Run the existing test command directly for a one-off check. For repeat use, wrap that same command in a project suite.

```powershell
chariot init
chariot new project:unit
```

Chariot uses the Git root even from a subdirectory. Outside Git it looks for the nearest existing suite directory. For a new standalone project, run `chariot init` at its root. The command creates the directory. The starter at `.agents/chariot/suites/unit.test.cjs` reports incomplete until you replace its placeholder. Chariot refuses to overwrite an existing file.

This example calls a specific Node test file relative to the project root. Use the project's actual test command and explicit arguments. Avoid a recursive test discovery command that could run the adapter itself.

```js
const test = require('node:test')
const assert = require('node:assert/strict')
const { spawnSync } = require('node:child_process')

test('order service tests', () => {
  const result = spawnSync(process.execPath, ['--test', 'tests/orders.test.cjs'], {
    timeout: 180000, windowsHide: true, stdio: 'ignore'
  })
  if (result.error) throw result.error
  assert.equal(result.status, 0, 'The order service tests failed')
})
```

Run `chariot run project:unit --no-ai` and check the receipt. Pantheon includes [`.agents/chariot/suites/unit.test.cjs`](../.agents/chariot/suites/unit.test.cjs) to run its Node, PowerShell, link, and `chariot-search` Rust tests in one pass. This adapter counts the whole command as one check. Use the underlying runner for individual test counts. Keep credentials and device details out of assertions.

For a private machine-wide suite, use `chariot new orders` and `chariot run orders`. Global suites run in the Chariot installation directory.

## Research and diagnosis

Circe receives up to 16 matching lines from tracked files under the current Git directory. The search ignores case and treats the term literally. Check cited lines against the source. Use `chariot find "fragment" [dir]` for deterministic filename lookups without model tokens. When Everything is running and portable `es.exe` is placed at `$ModelRoot\tools\es\es.exe`, `chariot find` queries Everything directly; otherwise it falls back to a bounded 10-second directory walk capped at 20 matches. Use `chariot screen "question" [image]` when `$ModelRoot\mmproj-Qwen3.5-4B.gguf` is installed to inspect either a live Android screenshot captured via `adb exec-out screencap -p` (requiring exactly one authorized device) or a local PNG, JPG, or WebP file; temporary copies under `$ModelRoot\tmp\` are deleted after each call. For public web research use the [optional OpenCode web profile](helios.md#server-and-opencode-settings) and approve the query separately.

Phaethon receives counts and up to four failures, or the last 4 KiB of a UTF-8 log for `diagnose`. Use a sanitized excerpt when logs contain private data. Chariot sends this material to the local llama.cpp server without shell tools. The controller reuses a warm server for the requested assistant and swaps an idle Chariot server when switching between Circe and Phaethon. A newly started server stays warm with prompt caching and unloads weights automatically after 600 idle seconds. Chariot never interrupts a manually started session of the other assistant. If a manual session is active, stop it or retry later. Model explanations can be wrong. The scripts own the recorded evidence.

## Search a large repository

Run these commands in the Git directory you want to search.

```powershell
chariot research --index
chariot research --semantic "Where does the app retry a failed upload?"
chariot research --semantic "Where does the app retry a failed upload?" --json
chariot research --keywords "upload retry"
chariot research --stop-embed
```

The first ranked search builds the index if you skip `--index`. Use `--index` to force a rescan. Both modes need the embedding model to build the index. A keyword query against a current index starts no model. For an exact string, keep using `chariot research "literal term"`.

[Chariot Search](../projects/chariot-search/src/main.rs) reads tracked UTF-8 source and Markdown files up to 512 KiB under the current directory. It skips symlinks and uses a list of supported extensions. It checks the Git index and working tree diff on each query. Changes trigger a rescan that reuses cached embeddings for unchanged chunks.

The Rust program ranks whole files by combining BM25 over paths and full file text with CPU embeddings of each file's path and up to 16 declarations or Markdown headings. Reciprocal rank fusion selects up to eight files, then splits files over 120 lines into 50-to-100-line structural chunks at function, type, or heading boundaries and returns the best-matching `path:start-end (Lline)` span per file. Add `--json` for structured agent output. Check the implementation before citing a result.

The tool starts a detached local CPU embedding server on loopback port `18090` protected by `$ModelRoot\state\secret` with `--sleep-idle-seconds 600`. Warm queries reuse that server without reloading weights or touching GPU VRAM. Run `chariot research --stop-embed` to stop it manually. It sends no queries to cloud providers and stores paths, token counts, and embeddings under `$ModelRoot\chariot\index`. Set `CHARIOT_MODEL_ROOT` when running `chariot-search` outside `$ModelRoot\chariot` (for example against `%LOCALAPPDATA%\Pan`, where it also checks `models\Qwen3-Embedding-0.6B-Q8_0.gguf`, `private\api.key`, and `runtime\b13576`). Treat the index directory as private and remove a project's cache when you retire the project.

### Install ranked search

Use the [Helios runtime](helios.md) and Rust with Cargo. Run the following from the Pantheon root after installing Chariot. Download [Qwen3-Embedding-0.6B-Q8_0.gguf](https://huggingface.co/Qwen/Qwen3-Embedding-0.6B-GGUF/blob/main/Qwen3-Embedding-0.6B-Q8_0.gguf) into `$ModelRoot`. The CPU folder below uses the Helios build of llama.cpp. Choose the matching CPU libraries on other machines. Without that folder the tool uses the main runtime with GPU offload disabled.

```powershell
$model = Join-Path $ModelRoot 'Qwen3-Embedding-0.6B-Q8_0.gguf'
if ((Get-FileHash $model).Hash -ne '06507c7b42688469c4e7298b0a1e16deff06caf291cf0a5b278c308249c3e439') {
    throw 'Unexpected embedding model checksum'
}
$env:CARGO_TARGET_DIR = Join-Path $ModelRoot 'tmp\search-target'
cargo build --locked --release --manifest-path projects/chariot-search/Cargo.toml
if ($LASTEXITCODE) { throw 'Rust build failed' }
Copy-Item "$env:CARGO_TARGET_DIR\release\chariot-search.exe" "$ModelRoot\chariot"
$cpu = New-Item -ItemType Directory -Force "$ModelRoot\chariot\cpu"
Get-ChildItem "$ModelRoot\runtime" -File |
    Where-Object Name -Match '^(llama-server\.exe|ggml(-base|-cpu-alderlake|-cpu-x64)?\.dll|libomp\.dll|llama(-common|-server-impl)?\.dll|mtmd\.dll)$' |
    Copy-Item -Destination $cpu.FullName
```

Refresh the CPU folder when you update llama.cpp. See the [Stage 5 measurements](../benchmarks/helios-optimization.md#stage-5-cpu-search) for the tradeoffs.

## Local voice, OCR, diff review, and logcat

Chariot includes four additional local commands that run without cloud tokens.

| Command | Local model or tool | Purpose |
| --- | --- | --- |
| `chariot voice FILE [--accurate]` | `whisper-cli.exe` (`ggml-base.en-q5_1.bin` default, `ggml-large-v3-turbo-q5_0.bin` with `--accurate`) | Transcribe audio on CPU (0 MiB VRAM). Use `--record [SEC]` to dictate from the microphone and copy the transcript to the clipboard. |
| `chariot ocr FILE [--pages START[-END]]` | `llama-mtmd-cli.exe` with `GLM-OCR-Q8_0.gguf` and `mmproj-GLM-OCR-Q8_0.gguf` (plus Poppler `pdftoppm` for PDFs) | Convert a PDF (default pages 1 to 10, max 20 per call) or PNG, JPG, or WebP document page to Markdown locally. Automatically switches to CPU when Circe or Phaethon holds the GPU. |
| `chariot review [staged\|working\|branch]` | Phaethon (`Qwen3.5-9B-IQ4_XS`) | Run a fast local diff sanity check for bugs, edge cases, debug leftovers, or private strings before cloud review. |
| `chariot logcat [--file LOG] [--filter TAG] [--no-ai]` | ADB + Phaethon (`Qwen3.5-9B-IQ4_XS`) | Filter and deduplicate Android crash or error lines from a connected device or saved log, then request Phaethon's root-cause diagnosis. Pass `--no-ai` to print filtered lines without starting Phaethon. |

Install optional voice and OCR weights outside this checkout under `$ModelRoot\tools\whisper` (`whisper-cli.exe` from `whisper.cpp` OpenBLAS x64, `ggml-base.en-q5_1.bin`, and `ggml-large-v3-turbo-q5_0.bin`) and `$ModelRoot\tools\ocr` (`GLM-OCR-Q8_0.gguf` and `mmproj-GLM-OCR-Q8_0.gguf`).

## Install on another Windows setup

Start with the [Helios model setup](helios.md). I tested Node.js 26.13.0 and Windows PowerShell. Set `$ModelRoot` to the existing private model directory outside the checkout. Keep its private model profiles, key and state files in place. Run these commands from the repository root after reviewing any existing files they replace.

```powershell
$source = 'devices\helios'
$runner = Join-Path $ModelRoot 'chariot'
$skill = Join-Path $HOME '.agents\skills\chariot'
New-Item -ItemType Directory -Force -Path "$runner\suites", "$runner\runs", $skill | Out-Null
Copy-Item "$source\bin\control.ps1","$source\bin\chariot.cmd" "$ModelRoot\bin"
Copy-Item "$source\chariot\*.cjs","$source\chariot\SKILL.md" $runner
Copy-Item "$source\chariot\suites\*.test.cjs" "$runner\suites"
Copy-Item "$runner\SKILL.md" $skill
$env:CARGO_TARGET_DIR = Join-Path $ModelRoot 'tmp\cli-target'
cargo build --release --manifest-path projects/chariot-cli/Cargo.toml
Copy-Item "$env:CARGO_TARGET_DIR\release\chariot-fast.exe" "$runner\chariot-fast.exe"
chariot run smoke --no-ai
```

When `chariot-fast.exe` is present beside `run.cjs`, [chariot.cmd](../devices/helios/bin/chariot.cmd) routes `status`, `find`, `logcat --no-ai`, and `--help` directly to the native Rust binary without starting Node.js. All other commands run through `run.cjs` as before.

The model directory's `bin` folder must be on PATH. Keep private suites in `chariot\suites` and receipts in `chariot\runs` under that directory. On Helios, Codex, Claude and OpenCode share the same skills directory. A running session may need a restart to refresh its catalog.

## Why the scripts own the results

In the [four runner trials](../benchmarks/test-runners.md) (where this pattern was tested as Workflow D), some assistants dropped receipt IDs. In the [warehouse comparison](../benchmarks/economy.md), both coordinators missed a test group. Chariot saves the receipt itself and only requests a diagnosis on failure. It skips the two model summaries used in the original benchmark. OpenCode remains optional and receives no automatic copy of the results.
