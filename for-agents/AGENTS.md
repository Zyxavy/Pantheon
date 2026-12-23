# Pantheon agent system map

This folder is the ICM system map for [Pantheon](../README.md). It tells AI agents where facts live, how scripts connect, and what a change hits without reading the whole repository. All publishing and privacy rules still live in [../AGENTS.md](../AGENTS.md).

## Where things live

| Folder | Role |
| --- | --- |
| [CONTEXT.md](CONTEXT.md) | How to walk this map, universes, and naming collisions |
| [_meta/schema.md](_meta/schema.md) | Closed node types, frontmatter rules, and verification rules |
| [_templates/](_templates/) | Blank starters for new object and process cards |
| [_tools/](_tools/) | `index.py` rebuilds `_index.md`; `links.py` checks relative links |
| [objects/CONTEXT.md](objects/CONTEXT.md) | Noun cards grouped into `devices`, `assistants`, and `infrastructure` |
| [processes/CONTEXT.md](processes/CONTEXT.md) | Verb cards for repeatable scripts and workflows |
| [effects/CONTEXT.md](effects/CONTEXT.md) | Change-impact index and external consumers outside the checkout |

## Name collisions to know up front

| Product word | Code or runtime name | Meaning |
| --- | --- | --- |
| Pan | `pan`, `pan-local/pan-qwen`, `pan-files`, `pan-search`, `~/Pan` | Assistant, WSL launcher, model ID, search agent, Rust MCP binary, and private workspace |
| Aethalides | `aethalides.py`, `all-MiniLM-L6-v2` | NPU semantic ranking helper and its current OpenVINO embedding model |
| Everything search | `everything_search`, `pan_everything_search`, `t3u-<8hex>-pan_everything_search` | Rust MCP tool, OpenCode alias, and T3-prefixed tool name |
| Athena | Qwen3.6 35B A3B trial | Retired Helios experiment marked ghost; weights deleted |

## Route by task

| If you need to | Open | Then stop at |
| --- | --- | --- |
| Understand a device, assistant, or script | [objects/CONTEXT.md](objects/CONTEXT.md) | One cluster `_index.md` plus one card |
| Trace how a workflow runs | [processes/CONTEXT.md](processes/CONTEXT.md) | One process card and its cited source |
| Check what an edit breaks inside or outside the repo | [effects/CONTEXT.md](effects/CONTEXT.md) | The listed object and process cards |
| Prepare a commit or edit docs | [processes/publish-check.md](processes/publish-check.md) | Public safety check and `$unslop` pass |
| Rebuild indexes or check links after editing this map | `python3 -I for-agents/_tools/index.py` and `links.py` | Zero broken links |

## Rules

- Keep source files in the repository root as the single source of truth; cards cite them and never duplicate specs.
- Keep context under 8,000 tokens per task: open this catalog, one hub, and only the cards your change hits.
- Never write real usernames, hostnames, IP addresses, API keys, or private files into this folder.
