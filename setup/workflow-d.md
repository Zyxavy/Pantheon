# Workflow D on Helios

Workflow D runs a named suite and saves a receipt before any model sees the results. A passing run uses no model tokens. Use the same command from a terminal or a T3 Code agent with shell access on Helios.

## Choose a role

| Task | Owner | Entry point |
| --- | --- | --- |
| File and documentation research | Circe | `workflow-d research "billing"` |
| Automated test execution | Workflow D scripts | `workflow-d run smoke` |
| Log interpretation and troubleshooting | Phaethon | `workflow-d diagnose "build.log"` |
| Large independent investigations | OpenCode, optional | Ask the parent agent to delegate a bounded investigation with a short evidence report. |

The [shared skill](../devices/helios/workflow-d/SKILL.md) contains these four roles. In a fresh Codex session use `$workflow-d`. Other providers can load the skill by name or run `workflow-d skill` to read it. The command also works without skill discovery. Agents need access to the Windows environment where the commands are installed.

## Run a suite

```powershell
workflow-d list
workflow-d run smoke
$LASTEXITCODE
workflow-d run android --no-ai
$LASTEXITCODE
workflow-d show
```

The smoke suite checks two synthetic examples. The Android suite needs ADB and exactly one authorized device. It checks boot completion and the package, activity and window services. It leaves apps and device settings alone. App testing needs a separate project suite.

| Exit code | Meaning |
| --- | --- |
| 0 | All checks passed. |
| 1 | A check failed or the test runner cancelled a check. |
| 2 | The suite was empty, skipped checks, contained unfinished tests or could not produce a complete report. Invalid commands also return 2. |

Failures take precedence over skips. Node can return 0 when all tests skip. Use the Workflow D exit code for automation. The receipt includes the original Node exit code, counts, timing and failure details. The launcher limits a suite to five minutes.

`workflow-d show` displays the newest receipt. Supply a receipt ID to retrieve a specific run. Use `workflow-d explain ID` to ask Phaethon about a saved failure without rerunning tests. A model outage leaves the saved result intact. Use `--no-ai` when a failure should stay out of model context.

## Add a project

Run `workflow-d new orders`. The command prints the path to a private Node test file. It refuses to overwrite a suite. Use a unique lowercase name per project. Replace the unfinished test with assertions or a call to an existing runner. This example calls a project's Node tests using an environment variable for its location.

```js
const test = require('node:test')
const assert = require('node:assert/strict')
const { spawnSync } = require('node:child_process')

test('order service tests', () => {
  const cwd = process.env.ORDERS_ROOT
  assert.ok(cwd, 'Set ORDERS_ROOT to the project directory')
  const result = spawnSync(process.execPath, ['--test'], {
    cwd, timeout: 180000, windowsHide: true, stdio: 'ignore'
  })
  if (result.error) throw result.error
  assert.equal(result.status, 0, 'The order service tests failed')
})
```

Set `ORDERS_ROOT` in the launching shell and run `workflow-d run orders`. This adapter counts the external command as one check. For individual counts, register each test with Node's test runner. Use fixed commands with explicit arguments and timeouts. Keep credentials and device details out of assertion messages. Suites run with your Windows permissions.

## Research and diagnosis

Circe receives up to 16 matching lines from tracked files under the current Git directory. The search ignores case and treats the term literally. Check cited lines against the source. For public web research use the [optional OpenCode web profile](helios.md#opencode) and approve the query separately.

Phaethon receives counts and up to four failures, or the last 4 KiB of a UTF-8 log for `diagnose`. Use a sanitized excerpt when logs contain private data. Workflow D sends this material to the local llama.cpp server without shell tools. It leaves an active managed model alone. If the controller is busy, retry later. Model explanations can be wrong. The scripts own the recorded evidence.

## Install on another Windows setup

Start with the [Helios model setup](helios.md). I tested Node.js 26.13.0 and Windows PowerShell. Set `$ModelRoot` to the existing private model directory outside the checkout. Keep its private model profiles, key and state files in place. Run these commands from the repository root after reviewing any existing files they replace.

```powershell
$source = 'devices\helios'
$runner = Join-Path $ModelRoot 'workflow-d'
$skill = Join-Path $HOME '.agents\skills\workflow-d'
New-Item -ItemType Directory -Force -Path "$runner\suites", "$runner\runs", $skill | Out-Null
Copy-Item "$source\bin\control.ps1","$source\bin\workflow-d.cmd" "$ModelRoot\bin"
Copy-Item "$source\workflow-d\*.cjs","$source\workflow-d\SKILL.md" $runner
Copy-Item "$source\workflow-d\suites\*.test.cjs" "$runner\suites"
Copy-Item "$runner\SKILL.md" $skill
workflow-d run smoke --no-ai
```

The model directory's `bin` folder must be on PATH. Keep private suites in `workflow-d\suites` and receipts in `workflow-d\runs` under that directory. On Helios, Codex, Claude and OpenCode share the same skills directory. A running session may need a restart to refresh its catalog.

## Why the scripts own the results

In the [four runner trials](../benchmarks/test-runners.md), some assistants dropped receipt IDs. In the [warehouse comparison](../benchmarks/economy.md), both coordinators missed a test group. The installed command saves the receipt itself and only requests a diagnosis on failure. It skips the two model summaries used in the original benchmark. OpenCode remains optional and receives no automatic copy of the results.
