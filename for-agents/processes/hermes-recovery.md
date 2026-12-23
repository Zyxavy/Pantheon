---
type: process
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Hermes recovery
description: Audit or restore Windows apps, desktop tiling, WSL 2 Debian, and optional Pan or Android stacks on Hermes
consumes: [../objects/devices/hermes.md, ../objects/infrastructure/hermes-bootstrap.md]
produces: [../objects/devices/hermes.md, ../objects/assistants/pan.md]
---

# Hermes recovery

Audits or rebuilds Hermes on Windows 11 and Debian WSL 2 from `bootstrap.ps1` without overwriting existing user configs.

## Input, movement, and output

The operator runs `bootstrap.ps1 -Device Hermes` with optional module switches (`-Audit`, `-Minimal`, `-DesktopOnly`, `-Include`, `-Full`). PowerShell checks Windows free space against `reserveGiB`, copies missing `.wslconfig`, YASB, komorebi, whkd, and 16 wallpaper templates, installs WinGet packages, ensures Debian on WSL 2, and delegates Linux setup to `provisioning/debian.sh`. The result is an idempotent Windows plus Debian workstation ready for private credentials and backups.

## Why this shape

Existing files are preserved individually (`[keep]`), downloads verify SHA-256 hashes, and mock tests (`tests/hermes.sh`, `tests/hermes.ps1`) exercise every path without touching live system configs.

## Steps

1. Validate mutually exclusive switches and load `devices/hermes/profile.json` (`bootstrap.ps1:13-23`).
2. Check host drive free space against `reserveGiB` (`80` GiB) (`bootstrap.ps1:47-50`).
3. Install missing `.wslconfig`, `Shared\{Incoming,Outgoing}`, 16 wallpapers, and YASB, komorebi, and whkd configs via `Install-Template` (`bootstrap.ps1:52-86`).
4. Ensure `Debian` exists in WSL 2 and install selected WinGet package IDs without upgrading existing ones (`bootstrap.ps1:88-107`).
5. Invoke `provisioning/debian.sh` inside Debian for base packages, `~/projects` layout, `~/.config/pantheon/shell.sh`, optional `android.sh`, optional `skills.sh`, and optional `provisioning/pan.ps1` (`bootstrap.ps1:114-139`, `provisioning/debian.sh:1-20`).

## If you change this

- **Hits:** `bootstrap.ps1`, `devices/hermes/profile.json`, `devices/hermes/recovery.md`, `provisioning/*.sh`, `provisioning/pan.ps1`, `tests/hermes.sh`, `tests/hermes.ps1`
- **Does not hit:** `devices/helios/` or `projects/pan/src/main.rs`

## Surfaces

| Surface | Role |
| --- | --- |
| `tests/hermes.sh` and `tests/hermes.ps1` | Offline test scripts with temporary destinations |
| `%USERPROFILE%` and Debian `$HOME` | Target configs when run without `-Audit` or `-WhatIf` |

## See

- Objects: [Hermes](../objects/devices/hermes.md), [Hermes bootstrap](../objects/infrastructure/hermes-bootstrap.md), [Pan](../objects/assistants/pan.md)
- Source: [bootstrap.ps1](../../bootstrap.ps1)
