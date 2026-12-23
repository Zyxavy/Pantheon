---
type: process
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Helios model switch
description: Exclusively start or stop Circe 4B and Phaethon 9B CUDA servers on Helios
consumes: [../objects/devices/helios.md, ../objects/assistants/circe.md, ../objects/assistants/phaethon.md]
produces: [../objects/assistants/circe.md, ../objects/assistants/phaethon.md]
---

# Helios model switch

Starts, checks, toggles, or stops Circe or Phaethon on Helios while guaranteeing at most one CUDA model runs at a time.

## Input, movement, and output

A user runs `circe` or `phaethon` with `on`, `off`, `toggle`, or `status` in Windows. `devices/helios/bin/control.ps1` locks `state\controller.lock`, validates the saved server process, stops the opposite assistant if running, and launches `llama-server.exe` on the profile's IPv4 loopback address. It waits up to 120 seconds for `/health` and writes `state\<agent>-process.json`.

## Why this shape

Both Q4 GGUF files total 8.42 GB against Helios's 6 GB of VRAM, and `localhost` resolved to IPv6 in PowerShell while OpenCode used IPv4. Exclusive locking plus explicit loopback URL parsing from the private profile prevents VRAM contention and health-check timeouts.

## Steps

1. Wrapper `circe.cmd` or `phaethon.cmd` delegates to `control.ps1` with `-Agent` and `-Action` (`devices/helios/bin/control.ps1:1-4`).
2. Acquire exclusive lock on `$ModelRoot\state\controller.lock` (`devices/helios/bin/control.ps1:102-104`).
3. Verify existing PID, start time, executable path, and command line via `Get-ManagedServer` (`devices/helios/bin/control.ps1:12-27`).
4. On `on` or `summarize`, parse `providers.helios.settings.baseURL` from `$ModelRoot\<agent>.json`, confirm loopback HTTP, stop the other assistant if active, check port availability, and start `llama-server.exe` with 16K Q8 Flash Attention, `--jinja`, `--fit-target 384`, `--cache-prompt --cache-ram 512`, and `--sleep-idle-seconds 600` (`devices/helios/bin/control.ps1:39-67`).
5. Poll `/health` up to 120 seconds and atomically write `state\<agent>-process.json` with `owner` (`manual` or `workflow-d`); kill the new server on failure (`devices/helios/bin/control.ps1:73-93`).
6. On `summarize`, reuse the requested server when warm, swap an idle `workflow-d` server of the other assistant, and refuse to interrupt a manually started session of the other assistant (`devices/helios/bin/control.ps1:95-133`).

## If you change this

- **Hits:** `devices/helios/bin/control.ps1`, `devices/helios/bin/{circe.cmd,phaethon.cmd}`, [setup/helios.md](../../setup/helios.md), and external copies under `$ModelRoot\bin\`
- **Does not hit:** `projects/pan/` or Hermes scripts

## Surfaces

| Surface | Role |
| --- | --- |
| `$ModelRoot\bin\{control.ps1,circe.cmd,phaethon.cmd}` | Installed Windows launchers |
| `$ModelRoot\{circe.json,phaethon.json}` | Private OpenCode profiles read for loopback `baseURL` |

## See

- Objects: [Helios](../objects/devices/helios.md), [Circe](../objects/assistants/circe.md), [Phaethon](../objects/assistants/phaethon.md)
- Source: [devices/helios/bin/control.ps1](../../devices/helios/bin/control.ps1)
