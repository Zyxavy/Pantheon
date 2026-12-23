# System map schema

Closed node types for `for-agents/`. Every card lives in one of two types and uses kebab-case filenames.

## Node types

| Type | Location | Template | Purpose |
| --- | --- | --- | --- |
| `object` | `objects/<cluster>/<slug>.md` | [../_templates/object.md](../_templates/object.md) | A durable device, assistant, binary, plugin, or bootstrap script |
| `process` | `processes/<slug>.md` | [../_templates/process.md](../_templates/process.md) | A repeatable command flow or operational check |

## Required frontmatter

### Object cards

```yaml
---
type: object
cluster: devices | assistants | infrastructure
universe: live | leftover | ghost
status: verified | stale | stub
verified_at: YYYY-MM-DD
commit: <short-sha>
title: <Human Title>
description: <One-line summary for generated _index.md>
entity: <relative path to owning file>
---
```

### Process cards

```yaml
---
type: process
status: verified | stale | stub
verified_at: YYYY-MM-DD
commit: <short-sha>
title: <Human Title>
description: <One-line summary for generated _index.md>
consumes: [../objects/<cluster>/<slug>.md]
produces: [../objects/<cluster>/<slug>.md]
---
```

## Verification rules

- Mark `status: verified` only when `verified_at`, `commit`, and `path:line` citations match the checked source files.
- Never edit `_index.md` by hand; regenerate with `for-agents/_tools/index.py`.
- Keep all links relative and verify them with `for-agents/_tools/links.py`.
- Never put real usernames, hostnames, IP addresses, secrets, or live private paths in any card; use `$HOME`, `%LOCALAPPDATA%`, `%USERPROFILE%`, or `$ModelRoot`.
