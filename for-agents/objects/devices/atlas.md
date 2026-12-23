---
type: object
cluster: devices
universe: live
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Atlas
description: Desktop PC linked via T3 Connect with no local model selected
entity: ../../../devices/atlas/README.md
---

# Atlas

Atlas is the desktop PC in Pantheon (`devices/atlas/README.md`) running OpenCode, Codex, and Antigravity through T3 Code with no local model.

## Why this shape

Atlas has a GT 710 and 16 GB of RAM, so it stays a remote-provider workstation linked via T3 Connect rather than hosting local GGUF models.

## Shape

- Hardware: Intel Core i5-2500K, 16 GB RAM, GT 710.
- Status: Draft page; operating system and machine-specific settings are still undocumented.

Citations: `devices/atlas/README.md:3-5`, `README.md:11`

## Connected to

- **owns:** none
- **owned-by:** [Pantheon](../../../README.md)
- **joins:** [Helios](helios.md), [Hermes](hermes.md) via T3 Connect
- **looks-like-but-is-not:** [Helios](helios.md) or [Hermes](hermes.md); Atlas has no local llama.cpp controller or provisioning scripts

## If you change this

- **Hits:** [README.md](../../../README.md) device table, [setup/t3-code.md](../../../setup/t3-code.md), [setup/t3-connect.md](../../../setup/t3-connect.md)
- **Does not hit:** `bootstrap.ps1`, `devices/helios/bin/`, or `projects/pan/`

## Surfaces

| Surface | Role |
| --- | --- |
| T3 Code and T3 Connect | Runs remote providers and links Atlas to Helios and Hermes |

## See

- Source: [devices/atlas/README.md](../../../devices/atlas/README.md)
