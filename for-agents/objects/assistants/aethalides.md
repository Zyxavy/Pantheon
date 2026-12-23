---
type: object
cluster: assistants
universe: live
status: verified
verified_at: 2026-12-23
commit: a8d4ec4
title: Aethalides
description: On-demand Intel AI Boost NPU semantic filename ranker using MiniLM and OpenVINO
entity: ../../../projects/pan/aethalides.py
---

# Aethalides

Aethalides (`projects/pan/aethalides.py`) is the on-demand NPU semantic ranking helper for Pan, currently backed by `sentence-transformers/all-MiniLM-L6-v2` on OpenVINO.

## Why this shape

Continuous NPU embedding slowed Pan's GPU generation by 21% in Stage 6.5, so Aethalides spawns per ranked query, reuses an on-disk OpenVINO compiled-model cache to cut compile time from ~1.4 s to ~85 ms, and exits immediately with zero idle RAM.

## Shape

- Input on stdin: JSON tuple `(topic, names)` up to 20 basenames; output on stdout: JSON index permutation sorted by descending cosine similarity.
- Fixed sequence shape `[1, 32]` with mean pooling over non-padded tokens and L2 normalization.
- Cache path: `%LOCALAPPDATA%\Pan\Aethalides\compiled` (`44.12 MiB`); falls back to uncached NPU compilation on `RuntimeError`.
- Language policy: keep Python unless a Rust port cuts median end-to-end ranked search latency by at least 10% (`0.53 s`).

Citations: `projects/pan/aethalides.py:11-41`, `projects/pan/src/main.rs:261-296`, `projects/pan/SPEC.md:232-254`

## Connected to

- **owns:** none
- **owned-by:** [Hermes](../devices/hermes.md)
- **joins:** [Pan search MCP](../infrastructure/pan-search-mcp.md), [Pan](pan.md), [Pan search and rank](../../processes/pan-search-and-rank.md)
- **looks-like-but-is-not:** [Pan](pan.md); Aethalides cannot chat, run tools, or read file contents, and its name persists if MiniLM is swapped for another embedding model

## If you change this

- **Hits:** `projects/pan/src/main.rs` (`rank_with_aethalides`), installed `%LOCALAPPDATA%\Pan\Aethalides\aethalides.py`, `projects/pan/tests/smoke.py --rank`
- **Does not hit:** ordinary literal filename searches or `projects/pan/windows/pan.ps1`

## Surfaces

| Surface | Role |
| --- | --- |
| `%LOCALAPPDATA%\Pan\Aethalides\aethalides.py` | Manual installed copy executed by `pan-search` via Windows `env/Scripts/python.exe` |
| `%LOCALAPPDATA%\Pan\Aethalides\compiled` | OpenVINO compiled NPU blob cache on Windows |

## See

- Source: [projects/pan/aethalides.py](../../../projects/pan/aethalides.py)
- As-built benchmarks: [benchmarks/pan.md](../../../benchmarks/pan.md)
