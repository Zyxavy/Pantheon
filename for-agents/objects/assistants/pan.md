---
type: object
cluster: assistants
universe: live
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Pan
description: Hermes GPU assistant running Qwen3.5 4B via Windows llama.cpp Vulkan and OpenCode
entity: ../../../projects/pan/README.md
---

# Pan

Pan (`projects/pan/README.md`) is the local Hermes assistant served as `pan-local/pan-qwen` in OpenCode, controlled by the WSL `pan` launcher and Windows `pan.ps1` manager.

## Why this shape

Separating a single-tool `pan-files` default agent from the approval-gated `build` agent and filtering T3 tool definitions through `pan-tools.mjs` keeps requests inside Pan's 16,384-token window and prevents cross-tool errors.

## Shape

- Runtime flags in `projects/pan/windows/pan.ps1`: `--alias pan-qwen`, `--gpu-layers all`, `--ctx-size 16384`, `--parallel 1`, `--jinja`, `--reasoning off`, `--flash-attn on`, `-ctk q8_0 -ctv q8_0`, `--cache-prompt --cache-ram 512`, `--sleep-idle-seconds 600`.
- Launcher in `projects/pan/bin/pan`: serializes transitions with `flock`, syncs `pan.ps1` into `%LOCALAPPDATA%\Pan\control`, checks `/health`, and writes `~/.config/pan/base-url`.
- Verified reliability: 47 of 50 and 46 of 50 in Stage 7.7 reruns using rotating Tavily, Exa, and Firecrawl web search (`"websearch": {"provider": "random"}`).

Citations: `projects/pan/windows/pan.ps1:67-70`, `projects/pan/bin/pan:22-50`, `projects/pan/SPEC.md:9-23`

## Connected to

- **owns:** [Pan search MCP](../infrastructure/pan-search-mcp.md), [Pan tools plugin](../infrastructure/pan-tools-plugin.md)
- **owned-by:** [Hermes](../devices/hermes.md)
- **joins:** [Aethalides](aethalides.md), [Pan server lifecycle](../../processes/pan-server-lifecycle.md), [Pan search and rank](../../processes/pan-search-and-rank.md)
- **looks-like-but-is-not:** [Aethalides](aethalides.md) is the NPU embedding helper, not a chat agent; [Circe](circe.md) uses the same 4B model but runs on Helios CUDA

## If you change this

- **Hits:** `projects/pan/windows/pan.ps1`, `projects/pan/bin/pan`, `projects/pan/SPEC.md`, private `~/Pan/opencode.json` and `~/Pan/AGENTS.md` (must stay synchronized with `SPEC.md` and `src/main.rs`)
- **Does not hit:** [Circe](circe.md), [Phaethon](phaethon.md), or `devices/helios/bin/control.ps1`

## Surfaces

| Surface | Role |
| --- | --- |
| `~/.local/bin/pan` | External WSL symlink pointing directly to `projects/pan/bin/pan` |
| `%LOCALAPPDATA%\Pan\control\pan.ps1` | Synced automatically from `projects/pan/windows/pan.ps1` |
| `~/Pan/opencode.json` and `~/Pan/AGENTS.md` | Private local runtime config outside this checkout |

## See

- Source: [projects/pan/windows/pan.ps1](../../../projects/pan/windows/pan.ps1)
- As-built spec: [projects/pan/SPEC.md](../../../projects/pan/SPEC.md)
