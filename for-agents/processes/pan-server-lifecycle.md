---
type: process
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Pan server lifecycle
description: Start, check, toggle, and stop the Windows llama.cpp Vulkan server from Debian WSL
consumes: [../objects/devices/hermes.md, ../objects/assistants/pan.md]
produces: [../objects/assistants/pan.md]
---

# Pan server lifecycle

Manages Hermes's Windows `llama-server.exe` process from Debian WSL using `pan on`, `pan off`, `pan toggle`, and `pan status`.

## Input, movement, and output

A user or script invokes `pan` in WSL with one action (`on`, `off`, `toggle`, or `status`). `projects/pan/bin/pan` acquires an exclusive `flock`, syncs `projects/pan/windows/pan.ps1` into `%LOCALAPPDATA%\Pan\control\`, passes the Debian default gateway to PowerShell, and waits for `/health` on start. On success, it atomically writes `http://<gateway>:18080/v1` to `~/.config/pan/base-url` and records process identity in `%LOCALAPPDATA%\Pan\private\server.json`.

## Why this shape

Windows treats scripts on the WSL share as remote, and `127.0.0.1` on Windows is unreachable over WSL NAT. Copying `pan.ps1` locally, binding only to the verified `vEthernet (WSL*)` gateway IP, and checking PID plus start time and command line before shutdown keep the endpoint local and safe.

## Steps

1. Parse one action and lock `~/.config/pan/control.lock` (`projects/pan/bin/pan:3-23`).
2. Copy `windows/pan.ps1` into `%LOCALAPPDATA%\Pan\control\` if changed (`projects/pan/bin/pan:24-28`).
3. Read the `eth0` default IPv4 gateway and invoke `pan.ps1` (`projects/pan/bin/pan:30-34`).
4. In `pan.ps1`, `Get-PanProcess` validates PID, start time, executable path, and command line against `server.json` (`projects/pan/windows/pan.ps1:14-30`).
5. On `on`, verify runtime, model, non-empty `api.key`, matching `vEthernet (WSL*)` adapter, and free port 18080, then launch detached `llama-server.exe` with 16K Q8 Flash Attention flags and 600 s idle sleep (`projects/pan/windows/pan.ps1:53-92`).
6. In `bin/pan`, poll `http://<gateway>:18080/health` up to 90 s (stopping the server on failure), then atomically update `~/.config/pan/base-url` (`projects/pan/bin/pan:36-50`).

## If you change this

- **Hits:** `projects/pan/bin/pan`, `projects/pan/windows/pan.ps1`, `~/.local/bin/pan` symlink, `%LOCALAPPDATA%\Pan\control\pan.ps1`, and `~/Pan/opencode.json` (`baseURL` and context limit)
- **Does not hit:** `projects/pan/src/main.rs` or `projects/pan/aethalides.py`

## Surfaces

| Surface | Role |
| --- | --- |
| `~/.local/bin/pan` | External WSL symlink executing `projects/pan/bin/pan` |
| `~/.config/pan/{base-url,control.lock,api.key}` | Endpoint, lock, and key symlink read by OpenCode |
| `%LOCALAPPDATA%\Pan\private\{server.json,server.log}` | Process state and Vulkan logs |

## See

- Objects: [Hermes](../objects/devices/hermes.md), [Pan](../objects/assistants/pan.md)
- Source: [projects/pan/bin/pan](../../projects/pan/bin/pan)
