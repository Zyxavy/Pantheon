# T3 Code

I use T3 Code on [Atlas](../devices/atlas/README.md), [Helios](../devices/helios/README.md), and [Hermes](../devices/hermes/README.md). I choose [OpenCode](../tools/opencode.md), [Codex](../tools/codex.md), or [Antigravity](../tools/antigravity.md) for each thread.

On Helios I use [Chariot](chariot.md) for file research, semantic code search, automated checks, local diff review, OCR, voice dictation, and troubleshooting. Load the [shared skill](../devices/helios/chariot/SKILL.md) or run `chariot skill` for the same instructions.

## Cross-device offloading (Hermes to Helios)

[T3 Connect](t3-connect.md) links T3 Code environments across devices without exposing local servers directly on the LAN. When working on [Hermes](../devices/hermes/README.md) on battery power, offload heavy CUDA, Android, or multi-module build tasks to a linked Helios environment:

1. Link Hermes and Helios in T3 Code via T3 Connect (check status with `t3_environment_links`).
2. Delegate heavy build, Gradle, `chariot run`, `chariot screen`, or Phaethon diagnosis work to the Helios environment while keeping lightweight editing and [Pan](../projects/pan/README.md) file lookups local on Hermes.
3. Keep model weights, receipts, and raw logs on the machine that runs them and return only compact summaries to the parent thread.

I still need to document installation steps on each machine, default agent selection per project, and approval rules. The [orchestration benchmark](../benchmarks/t3-code.md) compares direct calls to Circe and Phaethon with using HY4 Flash subagents on synthetic files on Helios.
