---
type: object
cluster: devices
universe: live
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Helios
description: Windows 11 laptop with RTX 4050 6 GB hosting Circe and Phaethon
entity: ../../../devices/helios/README.md
---

# Helios

Helios is the Windows 11 Home laptop (`devices/helios/README.md`) running local CUDA llama.cpp models for Circe and Phaethon under OpenCode 2.5.1.

## Why this shape

With 6 GB of dedicated VRAM and 24 GB of system RAM, Helios fits one 4B or 9B Q4 model at a time on CUDA but cannot hold both simultaneously or run a 35B MoE without exhausting host RAM.

## Shape

- Hardware: Intel Core i5-13500HX, 24 GB RAM, NVIDIA GeForce RTX 4050 Laptop GPU with 6 GB VRAM.
- Exclusive controller: `devices/helios/bin/control.ps1` with `circe.cmd` and `phaethon.cmd` wrappers.
- Retired trials in ghost universe: Athena (`Qwen3.6 35B A3B`, weights deleted), `OxCoder 9B`, and `Qwen3.5 9B Q3_K_M`.

Citations: `devices/helios/README.md:5-27`, `devices/helios/bin/control.ps1:1-108`

## Connected to

- **owns:** [Circe](../assistants/circe.md), [Phaethon](../assistants/phaethon.md)
- **owned-by:** [Pantheon](../../../README.md)
- **joins:** [Atlas](atlas.md), [Hermes](hermes.md) via T3 Connect; [Helios model switch](../../processes/helios-model-switch.md); [Helios recovery](../../processes/helios-recovery.md)
- **looks-like-but-is-not:** [Hermes](hermes.md); Helios runs OpenCode natively on Windows with CUDA rather than WSL 2 with Vulkan

## If you change this

- **Hits:** [setup/helios.md](../../../setup/helios.md), [devices/helios/recovery.md](../../../devices/helios/recovery.md), [Circe](../assistants/circe.md), [Phaethon](../assistants/phaethon.md), [Helios model switch](../../processes/helios-model-switch.md), [Helios recovery](../../processes/helios-recovery.md), and outside copies under `$ModelRoot\bin\`
- **Does not hit:** `projects/pan/` or `provisioning/debian.sh`, which target Hermes only

## Surfaces

| Surface | Role |
| --- | --- |
| `$ModelRoot\bin\{control.ps1,circe.cmd,phaethon.cmd}` | External installed copies on Helios Windows |
| `$ModelRoot\state\{secret,controller.lock,*-process.json}` | Private local key, lock, and PID records outside repo |

## See

- Source: [devices/helios/README.md](../../../devices/helios/README.md)
- As-built setup: [setup/helios.md](../../../setup/helios.md)
