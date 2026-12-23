---
type: object
cluster: assistants
universe: live
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Phaethon
description: Helios debugging assistant running Qwen3.5 9B IQ4_XS on CUDA
entity: ../../../projects/phaethon/README.md
---

# Phaethon

Phaethon (`projects/phaethon/README.md`) is the small-bug debugging assistant on Helios, invoked via `phaethon.cmd` and `devices/helios/bin/control.ps1` with llama-server alias `phaethon`.

## Why this shape

Qwen3.5 9B IQ4_XS (`5.17 GB`) fits Helios's 6 GB VRAM margin (`4,709 MiB` used, `30.25 tokens/s`) with 33.4% faster decode than `Q4_K_M` while keeping 4-bit instruction and permission-denial fidelity (`3/3` denials vs `0/3` on `UD-Q3_K_XL`).

## Shape

- Model: `Qwen3.5-9B-IQ4_XS.gguf` (`5.17 GB`), 16,384 context, Q8 KV caches, Flash Attention on, `--jinja`, `--fit-target 384`, `--cache-prompt --cache-ram 512`, `--sleep-idle-seconds 600`, thinking off.
- Permissions: asks before shell commands and file edits, caps turns at `steps: 8` with `compaction.auto: false`, stop-on-denial rules, and `helios-tools.mjs`.
- Exclusive execution: starting Phaethon stops Circe first via `controller.lock`.

Citations: `projects/phaethon/README.md:3-16`, `devices/helios/bin/control.ps1:45-60`, `benchmarks/phaethon.md:11-38`

## Connected to

- **owns:** none
- **owned-by:** [Helios](../devices/helios.md)
- **joins:** [Circe](circe.md), [Helios model switch](../../processes/helios-model-switch.md)
- **looks-like-but-is-not:** [Circe](circe.md) (read-only 4B search assistant) or retired Athena (`Qwen3.6 35B A3B`, ghost universe)

## If you change this

- **Hits:** `devices/helios/bin/control.ps1`, `devices/helios/bin/phaethon.cmd`, [setup/helios.md](../../../setup/helios.md), external `$ModelRoot\bin\` and `$ModelRoot\phaethon.json`
- **Does not hit:** `projects/pan/` or Hermes scripts

## Surfaces

| Surface | Role |
| --- | --- |
| `$ModelRoot\bin\phaethon.cmd` and `control.ps1` | Installed copies on Helios |
| `$ModelRoot\phaethon.json` | Private OpenCode profile supplying IPv4 loopback `baseURL` |

## See

- Source: [devices/helios/bin/control.ps1](../../../devices/helios/bin/control.ps1)
- As-built doc: [projects/phaethon/README.md](../../../projects/phaethon/README.md)
