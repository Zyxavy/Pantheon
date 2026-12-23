---
type: object
cluster: infrastructure
universe: live
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Pan search MCP server
description: Rust stdio MCP binary pan-search exposing everything_search across Windows and Debian
entity: ../../../projects/pan/src/main.rs
---

# Pan search MCP server

The Rust MCP server (`projects/pan/src/main.rs`, installed as `pan-search`) exposes one stdio tool, `everything_search`, which searches Windows via Everything CLI (`es.exe`), walks Debian WSL `/home`-first, and optionally delegates ranking to Aethalides.

## Why this shape

Using a compiled Rust binary with strict input validation keeps filename lookups fast, prevents shell or regex injection into `es.exe`, returns basenames by default to reduce path exposure, and keeps only one MCP tool so OpenCode built-in tools are never duplicated.

## Shape

- Required fields on `Search`: `query` and `scope` (`windows`, `wsl`, `device`). Optional: `extension`, `exact`, `limit` (`1..=20`), `include_paths` (default `false`), `rank_by`.
- Windows search (`windows()`): calls `$PAN_WINDOWS_DIR/tools/es/es.exe` with 10 s timeout, max 100 candidates, temporary UTF-8 export in `private/`.
- Linux search (`linux()`): 9 s timeout, same-filesystem `WalkDir` skipping `/proc`, `/sys`, `/dev`, `/run` and symlinks, sorting `/home` then `/root` before other trees.
- Output (`Matches`): `paths`, `returned_count`, `truncated`, `incomplete`, `display`, and optional `warnings`. Six unit tests in `mod tests`.

Citations: `projects/pan/src/main.rs:11-47`, `projects/pan/src/main.rs:147-259`, `projects/pan/src/main.rs:301-344`

## Connected to

- **owns:** none
- **owned-by:** [Pan](../assistants/pan.md)
- **joins:** [Aethalides](../assistants/aethalides.md), [Pan tools plugin](pan-tools-plugin.md), [Pan search and rank](../../processes/pan-search-and-rank.md)
- **looks-like-but-is-not:** OpenCode's built-in `glob` and `grep` tools, which only search the active WSL project rather than the Windows Everything index or full Debian root

## If you change this

- **Hits:** `projects/pan/tests/smoke.py`, `projects/pan/SPEC.md` (`pan-files` system prompt), compiled external binary `$HOME/.local/share/pan/bin/pan-search`, and T3 MCP registration
- **Does not hit:** `projects/pan/windows/pan.ps1` or `projects/pan/bin/pan`

## Surfaces

| Surface | Role |
| --- | --- |
| `$HOME/.local/share/pan/bin/pan-search` | Installed release binary registered in T3 Code Pan project MCP settings |
| `PAN_WINDOWS_DIR` | Required environment variable locating `tools/es/es.exe`, `private/`, and `Aethalides/` |

## See

- Source: [projects/pan/src/main.rs](../../../projects/pan/src/main.rs)
- As-built spec: [projects/pan/SPEC.md](../../../projects/pan/SPEC.md)
