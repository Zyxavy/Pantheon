---
type: object
cluster: devices
universe: live
status: verified
verified_at: 2026-12-24
commit: pending
title: Atlas
description: Desktop PC running CPU-only local specialists (Maia, Hyas, Calypso, Aegle) and linked via T3 Connect
entity: ../../../devices/atlas/README.md
---

# Atlas

Atlas is the Windows 11 desktop PC in Pantheon (`devices/atlas/README.md`) running native Windows OpenCode, Codex, and Antigravity through T3 Code, plus four CPU-only local specialists (`Maia`, `Hyas`, `Calypso`, `Aegle`), linked to Helios and Hermes via T3 Connect.

## Why this shape

Atlas has an Intel Core i5-2500K (4C/4T, AVX1 only), 16 GB DDR3 RAM, a GT 710 (unsupported by modern CUDA), a 120 GB `C:` SSD, and a 1 TB `D:` HDD. It runs compact CPU-only specialists under `D:\Models` with `--threads 3 --threads-batch 4 --load-mode none` and hands off heavier workloads to Helios, Hermes, or cloud providers.

## Shape

- Hardware: Intel Core i5-2500K, 16 GB DDR3 RAM, GT 710 (unused for inference), 120 GB SSD (`C:`) + 1 TB HDD (`D:`).
- Specialists: Maia (`Qwen3.5-2B-Q4_K_M`), Hyas (`LFM3-1.7B-Q4_K_M`), Calypso (`embeddinggemma-300M-Q8_0` + `bge-reranker-v2-m3-Q4_K_M`), and Aegle (`rapidocr-onnxruntime` + `pypdfium2`).
- Provisioning: `bootstrap.ps1 -Device Atlas` and `provisioning/atlas-models.ps1`.

Citations: `devices/atlas/README.md:1-29`, `setup/atlas.md:1-76`, `benchmarks/atlas.md:1-31`, `README.md:9`

## Connected to

- **owns:** `devices/atlas/bin/control.ps1`, `devices/atlas/opencode/atlas-tools.mjs`, `devices/atlas/tools/calypso.py`, `devices/atlas/tools/aegle.py`, `provisioning/atlas-models.ps1`
- **owned-by:** [Pantheon](../../../README.md)
- **joins:** [Helios](helios.md), [Hermes](hermes.md) via T3 Connect
- **looks-like-but-is-not:** [Helios](helios.md) (CUDA GPU); Atlas uses CPU-only `llama.cpp` (`ggml-cpu-sandybridge.dll`) and ONNX Runtime

## If you change this

- **Hits:** [README.md](../../../README.md), [bootstrap.ps1](../../../bootstrap.ps1), [setup/atlas.md](../../../setup/atlas.md), [provisioning/atlas-models.ps1](../../../provisioning/atlas-models.ps1)
- **Does not hit:** `devices/helios/bin/` or `projects/pan/`

## Surfaces

| Surface | Role |
| --- | --- |
| `maia` / `hyas` | Mutually exclusive CPU `llama-server.exe` launchers on `127.0.0.1:18089` |
| `calypso` | On-demand CPU embedding and reranking CLI |
| `aegle` | On-demand ONNX CPU OCR CLI for images and PDFs |
| T3 Code and T3 Connect | Runs local and remote providers and links Atlas to Helios and Hermes |

## See

- Source: [devices/atlas/README.md](../../../devices/atlas/README.md)
- Setup: [setup/atlas.md](../../../setup/atlas.md)
- Benchmarks: [benchmarks/atlas.md](../../../benchmarks/atlas.md)
