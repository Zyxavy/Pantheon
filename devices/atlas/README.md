# Atlas

Atlas is my desktop PC running Windows 11 Home. I run [T3 Code](../../setup/t3-code.md) and OpenCode 2.5.1 natively on Windows, and [T3 Connect](../../setup/t3-connect.md) links Atlas to Helios and Hermes for heavier workloads. Use [bootstrap.ps1](../../bootstrap.ps1) with `-Device Atlas` and the [Atlas recovery guide](recovery.md) to rebuild Atlas after a reset.

| Component | Hardware |
| --- | --- |
| Processor | Intel Core i5-2500K (4 cores / 4 threads, AVX1) |
| Memory | 16 GB DDR3 RAM |
| Graphics | NVIDIA GeForce GT 710 (unused for inference) |
| Storage | 120 GB SATA SSD (`C:`) + 1 TB 7200 RPM HDD (`D:`) |

## Local specialists

Because the i5-2500K lacks AVX2/FMA and the GT 710 is unsupported by modern CUDA, Atlas runs compact CPU-only specialists instead of large general models. The [Atlas setup guide](../../setup/atlas.md) covers installation, llama.cpp tuning, the OpenCode tool-filter plugin, and launchers. Measured results live in [benchmarks/atlas.md](../../benchmarks/atlas.md).

| Specialist | Role | Model / Runtime | Size |
| --- | --- | --- | ---: |
| **Maia** | Read-only local search and Q&A | [Qwen3.5 2B Q4_K_M](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/tree/main) (`llama.cpp` CPU) | 1.18 GiB |
| **Hyas** | Fast utility scripts, SQL, and small edits | [LFM3 1.7B Q4_K_M](https://huggingface.co/LiquidAI/LFM3-1.7B-GGUF/tree/main) (`llama.cpp` CPU) | 1.02 GiB |
| **Calypso** | Semantic embedding and cross-encoder reranking | [EmbeddingGemma 300M Q8_0](https://huggingface.co/ggml-org/embeddinggemma-300M-GGUF/tree/main) + [BGE-Reranker-v2-M3 Q4_K_M](https://huggingface.co/gpustack/bge-reranker-v2-m3-GGUF/tree/main) | 736 MB |
| **Aegle** | Image and PDF OCR on CPU | RapidOCR (`onnxruntime`) + `pypdfium2` | ONNX venv |

## Retired trials

- **LFM3 1.7B QAD-Q4_0** reached 12.17 tok/s generation vs 10.81 tok/s for `Q4_K_M`, but prefill dropped from 34.14 to 21.74 tok/s (`-36%`), so Hyas stays on `Q4_K_M`.
- **Jina Reranker v3 0.6B GGUF** returned default pooling warnings (`pooling_type [-1]`) and inverted scores under `llama-server --reranking` because its listwise projector is external; Calypso uses `bge-reranker-v2-m3-Q4_K_M.gguf` instead.
