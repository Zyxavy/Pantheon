---
type: object
cluster: assistants
universe: live
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Circe
description: Helios read-only OpenCode assistant running Qwen3.5 4B Q4_K_M on CUDA
entity: ../../../projects/circe/README.md
---

# Circe

Circe (`projects/circe/README.md`) is the read-only file-search assistant on Helios, invoked via `circe.cmd` and `devices/helios/bin/control.ps1` with llama-server alias `circe`.

## Why this shape

Keeping Circe on a fast 4B model (`57 tokens/s`, `6.19 s` load) with `read`, `glob`, and `grep` only makes code lookups quick while preventing accidental edits or shell commands.

## Shape

- Model: `Qwen3.5-4B-Q4_K_M.gguf` (`2.74 GB`) with optional `mmproj-Qwen3.5-4B.gguf` (`675.6 MB` BF16 projector for `chariot screen`, `4,057 MiB` total VRAM), 16,384 context, Q8 KV caches, Flash Attention on, `--jinja`, `--fit-target 384`, `--cache-prompt --cache-ram 512`, `--sleep-idle-seconds 600`, thinking off.
- Exclusive execution: starting Circe stops Phaethon first so both models never compete for 6 GB of VRAM.
- Default profile starts offline with `steps: 6`, `compaction.auto: false`, stop-on-denial rules, and `helios-tools.mjs`; optional web profile gates web search behind approval.

Citations: `projects/circe/README.md:3-15`, `devices/helios/bin/control.ps1:45-60`, `benchmarks/README.md:16`

## Connected to

- **owns:** none
- **owned-by:** [Helios](../devices/helios.md)
- **joins:** [Phaethon](phaethon.md), [Helios model switch](../../processes/helios-model-switch.md)
- **looks-like-but-is-not:** [Pan](pan.md); both run Qwen3.5 4B Q4_K_M, but Circe uses Helios CUDA and OpenCode built-in file tools rather than Everything MCP or Aethalides

## If you change this

- **Hits:** `devices/helios/bin/control.ps1`, `devices/helios/bin/circe.cmd`, [setup/helios.md](../../../setup/helios.md), external `$ModelRoot\bin\` and `$ModelRoot\circe.json`
- **Does not hit:** `projects/pan/` or Hermes scripts

## Surfaces

| Surface | Role |
| --- | --- |
| `$ModelRoot\bin\circe.cmd` and `control.ps1` | Installed copies on Helios |
| `$ModelRoot\circe.json` | Private OpenCode profile supplying IPv4 loopback `baseURL` |

## See

- Source: [devices/helios/bin/control.ps1](../../../devices/helios/bin/control.ps1)
- As-built doc: [projects/circe/README.md](../../../projects/circe/README.md)
