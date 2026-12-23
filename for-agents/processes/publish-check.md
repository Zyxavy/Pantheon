---
type: process
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Publish check
description: Verify public safety, unslop writing rules, links, and tests before staging or committing Pantheon changes
consumes: [../objects/infrastructure/pan-search-mcp.md, ../objects/infrastructure/pan-tools-plugin.md, ../objects/infrastructure/hermes-bootstrap.md]
produces: [../objects/devices/hermes.md]
---

# Publish check

Verifies that every edited or added file in Pantheon is safe for a public repository, follows `$unslop`, resolves all links, and passes affected unit tests before staging or committing.

## Input, movement, and output

Working-tree changes across docs, scripts, or `for-agents/` enter review. The agent inspects `git status` and diffs for private data, regenerates `for-agents/` indexes, validates links across the repository, runs unit tests for touched code, and stages reviewed paths by name only. The output is a verified, leak-free staged diff ready to commit with a public or GitHub noreply email.

## Why this shape

Pantheon is public, and deleting an accidentally committed secret, username, IP address, or live config later still leaves it in Git history. Checking before staging blocks leaks before they enter the index.

## Steps

1. Review all changed docs against `$unslop` and public publishing rules (`AGENTS.md:14-39`).
2. Rebuild generated indexes and verify every relative link in `for-agents/` and the repo root:
   `python3 -I for-agents/_tools/index.py objects/devices objects/assistants objects/infrastructure processes` and `python3 -I for-agents/_tools/links.py . --skip logs` (`for-agents/CONTEXT.md:26-34`).
3. Run tests for touched code: `cargo test --release --locked` in `projects/pan`, `node --test projects/pan/tests/pan-tools.test.mjs`, and `bash tests/hermes.sh` as applicable.
4. Run `git status --short --untracked-files=all` and scan diffs for usernames, real hostnames, IPs, tokens, API keys, or links to private folders (`AGENTS.md:32-37`).
5. Stage reviewed paths by name only, then inspect `git diff --cached --name-status` and `git diff --cached` before committing (`AGENTS.md:34-36`).

## If you change this

- **Hits:** [../../AGENTS.md](../../AGENTS.md), `for-agents/_tools/links.py`, `for-agents/_tools/index.py`
- **Does not hit:** live runtimes on Hermes or Helios

## Surfaces

| Surface | Role |
| --- | --- |
| Every agent editing Pantheon | Runs this check before staging or publishing |

## See

- Objects: [Pan search MCP](../objects/infrastructure/pan-search-mcp.md), [Pan tools plugin](../objects/infrastructure/pan-tools-plugin.md), [Hermes bootstrap](../objects/infrastructure/hermes-bootstrap.md)
- Source: [AGENTS.md](../../AGENTS.md)
