---
name: pantheon
description: Route local preprocessing, RAG, OCR, builds, tests, and multi-device handoffs across the Pantheon fleet (Atlas, Helios, Hermes) via local MCPs and T3 Connect.
---

# Pantheon fleet routing

Check `t3_environment_links` before delegating to another machine so you only target online environments. Keep machine names, paths, and credentials out of unrelated project repositories.

| Machine | Hardware | Best roles | Local entrypoints |
| --- | --- | --- | --- |
| **Atlas** | i5-2500K (4C AVX1), 16 GB DDR3, CPU-only, Windows 11 | Sub-second local search, semantic ranking, cross-encoder reranking, CPU OCR, capped disk snapshots, warm short log summaries | `atlas` MCP (`atlas_find`, `atlas_disk`, `atlas_embed`, `atlas_rerank`, `atlas_ocr`); CLI `maia`/`hyas` (`127.0.0.1:18089`, mutually exclusive), `hyas summarize` |
| **Helios** | i5-13500HX, 24 GB RAM, RTX 4050 (6 GB VRAM), Windows 11 | Heavy local builds, Android/Flutter SDKs, automated test suites, GPU UI screenshot checks, local 9B failure diagnosis and diff review | `chariot` (`list`, `run`, `research`, `screen`, `diagnose`, `review`, `ocr`, `voice`), `circe`, `phaethon` |
| **Hermes** | Core Ultra 5 228V, 32 GB RAM, Arc 130V + Intel NPU, Debian WSL 2 | Linux/Debian builds and tests, portable battery dev, Windows + WSL filename search, disk usage snapshots, and NPU semantic ranking | `pan` (`on`, `off`, `status`, `toggle`, `review`, `screen`), `pan-search` MCP (`everything_search`, `disk_usage`, `semantic_rank`), warm Aethalides NPU worker |

## Routing rules

1. **Narrow context locally first.** On Atlas, call `atlas_find`, `atlas_embed` (~213 ms warm), `atlas_rerank` (~509 ms warm), `atlas_ocr`, or `atlas_disk` to filter candidates locally before loading large text or images into cloud context.
2. **Match model size to the task.** Never use Atlas 2B/1.7B models (`maia`, `hyas`) for security review, bug gating, or multi-file coding—benchmarks showed 2B diff review misses obvious secrets. Route heavy local reviews and test suites to **Helios** (`phaethon` / `chariot`), Linux checks to **Hermes**, and complex architecture or parallel implementation to frontier orchestrator/subagent models.
3. **Respect Atlas AVX1 constraints.** Keep `maia`/`hyas` threads short (`compaction.auto: false`, `atlas-tools.js` plugin active), expect ~20–24 s cold HDD load on `D:\Models`, and let warm Calypso servers (`18091`/`18092`) auto-sleep after 180 idle seconds.
4. **Never silently fall back to cloud** when the user explicitly requests local or offline execution. Report if a required local service or linked machine is offline.
