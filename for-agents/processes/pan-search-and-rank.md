---
type: process
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Pan search and rank
description: Execute filename lookup across Windows Everything and Debian WSL with optional Aethalides NPU ranking
consumes: [../objects/assistants/pan.md, ../objects/infrastructure/pan-search-mcp.md, ../objects/infrastructure/pan-tools-plugin.md]
produces: [../objects/assistants/aethalides.md]
---

# Pan search and rank

Runs a validated filename lookup through `pan-search` and optionally ranks up to 20 partial matches on Intel AI Boost via `aethalides.py`.

## Input, movement, and output

A user prompt in `pan-files` supplies a literal filename fragment, required `scope`, and optional `extension`, `exact`, `limit`, `include_paths`, or `rank_by`. OpenCode filters tool schemas through `pan-tools.mjs`, dispatches `everything_search` over stdio to `pan-search`, queries `es.exe` and/or walks Debian `/home`-first, and optionally pipes basenames to `aethalides.py` on the NPU. The server returns a `Matches` JSON payload with basenames (or full paths when requested), `returned_count`, coverage `warnings`, and a plain-text `display` string.

## Why this shape

Separating `pan-files` from `build`, requiring explicit `scope`, walking `/home` first on Debian, and spawning Aethalides on demand prevent 16K context overflow, cold-walk timeouts, and the 21% GPU slowdown caused by continuous NPU embedding.

## Steps

1. `pan-tools.mjs` trims the OpenCode request for `pan-files` to one Pan search tool (`projects/pan/opencode/pan-tools.mjs:8-11`).
2. `Search::validate` enforces required `scope`, literal characters, extension syntax, limit `1..=20`, and rejects `rank_by` on `exact` lookups (`projects/pan/src/main.rs:50-81`).
3. For `windows` or `device`, `windows()` exports up to 101 Everything regex matches to a temp file in `private/`, validates local drive paths, and marks `incomplete` at 100 candidates (`projects/pan/src/main.rs:147-208`).
4. For `wsl` or `device` when room remains, `linux()` sorts `/home` then `/root` before other root trees and walks the same filesystem with a 9-second cap (`projects/pan/src/main.rs:210-259`).
5. When `rank_by` is present and more than one match exists, `rank_with_aethalides` pipes up to 20 basenames to `aethalides.py` with a 15-second timeout; `aethalides.py` loads the cached OpenVINO NPU model and prints the cosine-ranked index order (`projects/pan/src/main.rs:261-296`, `projects/pan/aethalides.py:18-41`).
6. `Matches::finish` truncates to `limit`, strips directories unless `include_paths` is true, and formats `display` plus `warnings` (`projects/pan/src/main.rs:124-144`).

## If you change this

- **Hits:** `projects/pan/src/main.rs`, `projects/pan/aethalides.py`, `projects/pan/SPEC.md` (`pan-files` prompt), `projects/pan/tests/smoke.py`, and installed binary `$HOME/.local/share/pan/bin/pan-search`
- **Does not hit:** `projects/pan/windows/pan.ps1` or Helios scripts

## Surfaces

| Surface | Role |
| --- | --- |
| T3 Code and OpenCode `pan-files` | Sends tool calls and renders plain-text reply |
| `es.exe` and Debian filesystem | Read-only filename sources |
| Intel AI Boost NPU | On-demand ranking worker when `rank_by` is set |

## See

- Objects: [Pan](../objects/assistants/pan.md), [Pan search MCP](../objects/infrastructure/pan-search-mcp.md), [Aethalides](../objects/assistants/aethalides.md), [Pan tools plugin](../objects/infrastructure/pan-tools-plugin.md)
- Source: [projects/pan/src/main.rs](../../projects/pan/src/main.rs)
