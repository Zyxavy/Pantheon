---
type: object
cluster: infrastructure
universe: live
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Pan tools OpenCode plugin
description: OpenCode 2.5.1 plugin filtering tool definitions so Pan stays inside 16K context
entity: ../../../projects/pan/opencode/pan-tools.mjs
---

# Pan tools OpenCode plugin

The OpenCode plugin (`projects/pan/opencode/pan-tools.mjs`, installed as `~/Pan/.opencode/plugins/pan-tools.js`) trims model tool definitions on `context`, `compaction`, and `generate` hooks for `pan-local/pan-qwen`.

## Why this shape

Without tool filtering, T3 Code's session tools pushed a single Pan request to 22,750 tokens (or 49,348 with inherited MCP servers), exceeding Pan's 16,384-token window. Filtering the tool list drops the first request to 2,570 tokens while keeping original tool objects intact so OpenCode can dispatch T3-prefixed MCP names.

## Shape

- Model guard: exits immediately unless `providerID === "pan-local"` and `id === "pan-qwen"`.
- `pan-files`: allows exactly one tool matching `pan_everything_search` or `/^t3u-[0-9a-f]{8}-pan_everything_search$/`, else sends `{}`.
- `build`: keeps only `read`, `glob`, `grep`, `edit`, `write`, `apply_patch`, `shell`, `websearch`, `webfetch`.
- Other agents on `pan-qwen`: receive `{}`. Tested by `node --test projects/pan/tests/pan-tools.test.mjs`.

Citations: `projects/pan/opencode/pan-tools.mjs:1-26`, `projects/pan/SPEC.md:277-293`

## Connected to

- **owns:** none
- **owned-by:** [Pan](../assistants/pan.md)
- **joins:** [Pan search MCP](pan-search-mcp.md)
- **looks-like-but-is-not:** OpenCode `permissions` in `opencode.json`; this plugin filters visible tool schemas and never grants permissions

## If you change this

- **Hits:** `projects/pan/tests/pan-tools.test.mjs`, external installed copy `$HOME/Pan/.opencode/plugins/pan-tools.js`, T3 MCP tool-name prefix matching
- **Does not hit:** other models or projects in OpenCode, or `projects/pan/src/main.rs`

## Surfaces

| Surface | Role |
| --- | --- |
| `$HOME/Pan/.opencode/plugins/pan-tools.js` | Manual installed copy loaded by OpenCode 2.5.1 in the private Pan workspace |

## See

- Source: [projects/pan/opencode/pan-tools.mjs](../../../projects/pan/opencode/pan-tools.mjs)
- Tests: [projects/pan/tests/pan-tools.test.mjs](../../../projects/pan/tests/pan-tools.test.mjs)
