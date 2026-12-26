# T3 Code

I use T3 Code on [Atlas](../devices/atlas/README.md), [Helios](../devices/helios/README.md), and [Hermes](../devices/hermes/README.md), choosing [OpenCode](../tools/opencode.md), [Codex](../tools/codex.md), or [Antigravity](../tools/antigravity.md) per thread. Load the shared [Pantheon fleet skill](../skills/pantheon/SKILL.md) to route work across machines.

## Machine roles and default agents

| Machine | Local tools in T3 Code | Typical thread choice |
| --- | --- | --- |
| [Atlas](../devices/atlas/README.md) | [Maia 2B, Hyas 1.7B, Calypso RAG, Aegle OCR, and `atlas` MCP](atlas.md) | Cloud providers for main coding and reviews; `atlas` MCP for local file search, RAG, and OCR; delegates heavy builds and Chariot checks to Helios via [T3 Connect](t3-connect.md) |
| [Helios](../devices/helios/README.md) | [Chariot](chariot.md), Circe 4B, Phaethon 9B, CPU `chariot-search`, Whisper, GLM-OCR | One cloud orchestrator driving `chariot` shell commands, plus standalone Circe or Phaethon threads in OpenCode |
| [Hermes](../devices/hermes/README.md) | [Pan](../projects/pan/README.md) 4B, Aethalides NPU, `pan-search` MCP | Cloud providers for main coding and Linux builds; private `~/Pan` project for `pan-files` lookups and offline `build` checks |

In the [Helios orchestration benchmark](../benchmarks/t3-code.md), one orchestrator calling local helpers directly matched a multi-agent team on accuracy with less overhead. Reserve multi-agent delegation for independent workstreams or separate review passes.

On Helios, load the [Chariot skill](../devices/helios/chariot/SKILL.md) or run `chariot skill` so agents know which local commands handle research, testing, screenshots, OCR, diff review, and log triage.

## Approval rules

- Keep `shell`, `edit`, `websearch`, and `webfetch` behind explicit approval (`ask`) on local OpenCode profiles (`~/Pan/opencode.json`, `circe.json`, `phaethon.json`, and Atlas `maia`/`hyas` profiles).
- Keep the stop-on-denial rule in local agent prompts so a rejected tool call ends the turn immediately with `Denied` instead of retrying or switching tools.
- Keep `compaction.auto` disabled on small local profiles and start a fresh thread before filling context.
- Disable unrelated inherited MCP servers on local model projects and keep the tool-filter plugins ([atlas-tools.mjs](../devices/atlas/opencode/atlas-tools.mjs), [helios-tools.mjs](../devices/helios/opencode/helios-tools.mjs), and [pan-tools.mjs](../projects/pan/opencode/pan-tools.mjs)) installed so tool schemas fit inside local context limits.

## Voice dictation

Use T3 Code's built-in voice input (**Settings -> Voice**) for everyday prompt dictation across Atlas, Helios, and Hermes. Keep [chariot voice](chariot.md#local-voice-ocr-diff-review-and-logcat) on Helios for offline CPU transcription of audio files or clipboard dictation without touching GPU VRAM.

## Cross-device offloading (Atlas and Hermes to Helios)

[T3 Connect](t3-connect.md) links environments across devices without exposing local servers on the LAN. When working on [Hermes](../devices/hermes/README.md) on battery power or from [Atlas](../devices/atlas/README.md), offload heavy CUDA, Android, or multi-module build tasks to a linked Helios environment:

1. Check linked environments with `t3_environment_links` and confirm Helios is reachable.
2. Delegate heavy builds, Gradle, `chariot run`, `chariot screen`, `chariot ocr`, or Phaethon diagnosis to Helios while keeping lightweight editing and local file lookups on Hermes or Atlas.
3. Keep model weights, receipts, and raw logs on the machine that runs them and return only compact summaries to the parent thread.
