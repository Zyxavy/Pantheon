---
type: object
cluster: devices
universe: live
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Hermes
description: Windows 11 plus Debian WSL 2 laptop with Intel Arc 130V and AI Boost NPU
entity: ../../../devices/hermes/README.md
---

# Hermes

Hermes is the Asus laptop (`devices/hermes/README.md`) splitting work across Debian on WSL 2 for T3 Code and OpenCode, and Windows 11 for Vulkan GPU inference, Intel AI Boost NPU ranking, Everything indexing, and desktop tiling.

## Why this shape

Running `llama-server.exe`, Everything, and OpenVINO on Windows gives direct access to the Intel Arc 130V Vulkan driver, NTFS index, and AI Boost NPU, while keeping development projects and OpenCode inside Debian WSL 2.

## Shape

- Hardware: Intel Core Ultra 5 228V, 32 GB shared RAM, Intel Arc 130V iGPU, Intel AI Boost NPU.
- WSL profile: `devices/hermes/wslconfig` caps WSL 2 at 16 GB RAM, 4 GB swap, and NAT networking.
- Recovery profile: `devices/hermes/profile.json` sets an 80 GiB Windows reserve and lists WinGet packages for base apps and YASB, komorebi, and whkd desktop tools.

Citations: `devices/hermes/README.md:5-14`, `devices/hermes/profile.json:1-10`, `devices/hermes/recovery.md:65-72`

## Connected to

- **owns:** [Pan](../assistants/pan.md), [Aethalides](../assistants/aethalides.md), [Hermes bootstrap](../infrastructure/hermes-bootstrap.md)
- **owned-by:** [Pantheon](../../../README.md)
- **joins:** [Pan server lifecycle](../../processes/pan-server-lifecycle.md), [Hermes recovery](../../processes/hermes-recovery.md)
- **looks-like-but-is-not:** [Helios](helios.md); Hermes uses shared unified memory and Vulkan over WSL NAT instead of discrete NVIDIA VRAM on loopback

## If you change this

- **Hits:** [Hermes bootstrap](../infrastructure/hermes-bootstrap.md), [Pan](../assistants/pan.md), [setup/windows-wsl.md](../../../setup/windows-wsl.md), `tests/hermes.sh`, `tests/hermes.ps1`
- **Does not hit:** `devices/helios/` or `setup/helios.md`

## Surfaces

| Surface | Role |
| --- | --- |
| `%USERPROFILE%\.wslconfig` | Installed from `devices/hermes/wslconfig` by `bootstrap.ps1` |
| `%USERPROFILE%\.config\yasb\`, `komorebi.json`, `whkdrc` | Installed from `devices/hermes/desktop/` |
| `~/Pan` and `~/.config/pan/` | Private WSL workspace and runtime endpoint outside repo |

## See

- Source: [devices/hermes/README.md](../../../devices/hermes/README.md)
- As-built recovery: [devices/hermes/recovery.md](../../../devices/hermes/recovery.md)
