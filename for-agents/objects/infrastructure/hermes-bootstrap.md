---
type: object
cluster: infrastructure
universe: live
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Hermes bootstrap and provisioning
description: Windows PowerShell and Debian WSL scripts that rebuild Hermes from a clean OS
entity: ../../../bootstrap.ps1
---

# Hermes bootstrap and provisioning

The Hermes bootstrap (`bootstrap.ps1` plus `provisioning/*.sh`, `provisioning/pan.ps1`, and `devices/hermes/` templates) restores Windows tools, YASB, komorebi, whkd, wallpapers, WSL 2 Debian, dev runtimes, and optional Android, Pan, and public skills modules.

## Why this shape

Splitting Windows template and WinGet installation (`bootstrap.ps1`) from Debian package and shell setup (`provisioning/debian.sh`) lets both sides support `-Audit` preview mode, preserve existing configs (`[keep]`), and run offline mock tests without mutating the live host.

## Shape

- Entry point: `bootstrap.ps1` with `-Device Hermes` or `-Device Helios`, `-Audit`, `-WhatIf`, `-Minimal`, `-Full`, `-DesktopOnly`, `-WallpaperDirectory`, `-DataRoot`, `-ModelRoot`, and `-Include Android,Pan,Models,Flutter,Utilities,Desktop,Skills`.
- Profiles and templates: `devices/hermes/profile.json`, `devices/helios/profile.json`, `wslconfig`, shared `devices/hermes/desktop/{config.yaml,styles.css,komorebi.json,whkdrc}`, and 16 wallpapers (14 third-party plus `folds.png` and `transit.png`).
- Provisioning scripts: `provisioning/debian.sh` (Hermes WSL), `provisioning/pan.ps1` (Hermes), `provisioning/helios-models.ps1`, `provisioning/helios-android.ps1`, and `provisioning/skills.ps1` (Helios).
- Mock test suites: `tests/hermes.sh` (Debian), `tests/hermes.ps1` (Hermes Windows), and `tests/helios.ps1` (Helios Windows).

Citations: `bootstrap.ps1:1-120`, `devices/hermes/profile.json:1-10`, `provisioning/debian.sh:1-20`

## Connected to

- **owns:** none
- **owned-by:** [Hermes](../devices/hermes.md)
- **joins:** [Hermes recovery](../../processes/hermes-recovery.md), [Helios recovery](../../processes/helios-recovery.md), [Pan](../assistants/pan.md)
- **looks-like-but-is-not:** `setup/helios.md`; the bootstrap installs files and packages while `setup/helios.md` explains local server tuning

## If you change this

- **Hits:** `devices/hermes/recovery.md`, `devices/helios/recovery.md`, `tests/hermes.sh`, `tests/hermes.ps1`, `tests/helios.ps1`, `devices/hermes/profile.json`, `devices/helios/profile.json`, and Windows desktop template destinations on next install
- **Does not hit:** `projects/circe/` or `projects/phaethon/`

## Surfaces

| Surface | Role |
| --- | --- |
| `%USERPROFILE%\.wslconfig`, `.config\yasb\`, `komorebi.json`, `whkdrc`, `Pictures\wallpapers\` | Created by `bootstrap.ps1` when absent |
| `~/.config/pantheon/shell.sh` | Installed by `provisioning/debian.sh` and sourced from `.bashrc` and `.profile` |

## See

- Source: [bootstrap.ps1](../../../bootstrap.ps1)
- As-built guide: [devices/hermes/recovery.md](../../../devices/hermes/recovery.md)
