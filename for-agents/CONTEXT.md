# Pantheon system map guide

This system map describes the [Pantheon](../README.md) repository so an agent with no prior context can locate owning files, trace workflows, and predict change impact in at most three reads.

## How to walk

1. Start at [AGENTS.md](AGENTS.md) to pick the right hub.
2. Open one hub: [objects/CONTEXT.md](objects/CONTEXT.md), [processes/CONTEXT.md](processes/CONTEXT.md), or [effects/CONTEXT.md](effects/CONTEXT.md).
3. Open only the cards relevant to your task, then follow each card's `See` link to the owning source file.

Do not read every card in `objects/` or `processes/` up front. One catalog, one hub, and one or two cards stay under 3,000 tokens.

## Universes

| Universe | Meaning | Examples in Pantheon |
| --- | --- | --- |
| `live` | Active configuration, scripts, or docs in force | Hermes, Helios, Pan, Aethalides, Circe, Phaethon, `pan-search`, `pan-tools.mjs`, `bootstrap.ps1` |
| `leftover` | Present and supported as fallback, not the daily path | Helios foreground `server.ps1` and `assistant.ps1` router workflow |
| `ghost` | Mentioned or tested, not wired in daily use | Athena 35B trial, OxCoder 9B, Qwen3.5 9B Q3, Helios `llama.vscode` autocomplete, draft pages (`atlas`, `t3-code`, `t3-connect`, `antigravity`, `codex`) |

## Intentional invariant notes

- Root [../AGENTS.md](../AGENTS.md) carries the public repository safety rules directly rather than routing them to a shelf so every agent tool reads them automatically on session start.
- Documentation prose follows `$unslop`, so process cards use plain headings instead of arrow symbols.

## Maintenance commands

Run from the repository root after adding or editing cards:

```bash
python3 -I for-agents/_tools/index.py objects/devices objects/assistants objects/infrastructure processes
python3 -I for-agents/_tools/links.py for-agents
python3 -I for-agents/_tools/links.py . --skip logs
```
