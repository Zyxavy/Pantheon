---
type: process
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Helios recovery
description: Audit or restore native Windows development tools, shared desktop configurations, CUDA local models, Workflow D, and optional mobile SDKs on Helios
consumes: [../objects/devices/helios.md, ../objects/infrastructure/hermes-bootstrap.md]
produces: [../objects/devices/helios.md, ../objects/assistants/circe.md, ../objects/assistants/phaethon.md]
---

# Helios recovery

Audits or rebuilds Helios natively on Windows 11 from `bootstrap.ps1 -Device Helios` without overwriting existing user configurations.

## Input, movement, and output

The operator runs `bootstrap.ps1 -Device Helios` with optional switches such as `-Audit`, `-Minimal`, `-DesktopOnly`, `-DataRoot`, `-ModelRoot`, `-Include`, and `-Full`. PowerShell checks free space on the system and data drives against `reserveGiB`, creates data folders and cache environment variables on `D:\` or `-DataRoot`, copies missing shared YASB, komorebi, whkd, and 16 wallpaper templates from `devices/hermes/desktop/`, installs selected WinGet, npm, Cargo, and VS Code packages, and runs optional model, Android, Flutter, and skills scripts. The result is an idempotent native Windows workstation ready for private credentials and backups.

## Why this shape

Existing files are preserved individually with `[keep]`. Helios shares the same desktop templates as Hermes, downloads verify SHA-256 hashes, and `tests/helios.ps1` exercises preview, template parity, and audit paths in temporary directories.

## Steps

1. Validate switches and load `devices/helios/profile.json` in `bootstrap.ps1`.
2. Resolve `-DataRoot` to `D:\` when present or `%USERPROFILE%` otherwise, resolve `-ModelRoot` to `$DataRoot\Models`, and check drive free space against the 80 GiB `reserveGiB`.
3. Create `$DataRoot\{Projects,dev,.pip-cache,.uv-cache,.npm-cache}` and set `PIP_CACHE_DIR` and `UV_CACHE_DIR` unless `-DesktopOnly` is set.
4. Install missing shared desktop templates (`config.yaml`, `styles.css`, `komorebi.json`, `whkdrc`, and 16 wallpapers) from `devices/hermes/desktop/`.
5. Install selected WinGet IDs, global npm packages, Cargo tools, and VS Code extensions without upgrading existing packages.
6. Run `provisioning/helios-models.ps1` for `-Include Models`, `provisioning/helios-android.ps1` for `-Include Android` or `Flutter`, and `provisioning/skills.ps1` for `-Include Skills` when selected.

## If you change this

- **Hits:** `bootstrap.ps1`, `devices/helios/profile.json`, `devices/helios/recovery.md`, `provisioning/helios-models.ps1`, `provisioning/helios-android.ps1`, `provisioning/skills.ps1`, `tests/helios.ps1`
- **Does not hit:** `provisioning/debian.sh`, `provisioning/pan.ps1`, or `projects/pan/`

## Surfaces

| Surface | Role |
| --- | --- |
| `tests/helios.ps1` | Offline test script with temporary destinations |
| `%USERPROFILE%`, `$DataRoot`, and `$ModelRoot` | Target configs, caches, SDKs, and model runtime when run without `-Audit` or `-WhatIf` |

## See

- Objects: [Helios](../objects/devices/helios.md), [Hermes bootstrap](../objects/infrastructure/hermes-bootstrap.md), [Circe](../objects/assistants/circe.md), [Phaethon](../objects/assistants/phaethon.md)
- Source: [bootstrap.ps1](../../bootstrap.ps1)
