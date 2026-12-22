# Helios

Helios is my Acer laptop running Windows 11 Home. I use [T3 Code](../../setup/t3-code.md) and OpenCode 2.5.1 on Windows.

| Component | Hardware |
| --- | --- |
| Processor | Intel Core i5-13500HX |
| Memory | 24 GB RAM |
| Dedicated graphics | NVIDIA GeForce RTX 4050 Laptop GPU with 6 GB of VRAM |
| Integrated graphics | Intel UHD Graphics |

## Local assistants

I use [Circe](../../projects/circe/README.md) to find files and [Phaethon](../../projects/phaethon/README.md) to investigate small bugs. The [Windows setup guide](../../setup/helios.md) covers installation, download recovery, the local server and the OpenCode launchers.

| Assistant | Model | Download |
| --- | --- | --- |
| Circe | [Qwen3.5 4B Q4_K_M](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/tree/main) | 2.74 GB |
| Phaethon | [Qwen3.5 9B Q4_K_M](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/tree/main) | 5.68 GB |

Circe uses the model planned for [Pan on Hermes](../../projects/pan/SPEC.md). I chose 9B for Phaethon because [Qwen reports](https://huggingface.co/Qwen/Qwen3.5-4B) better tool selection and coding scores. On Helios, the cost of loading the larger model matters for short tasks. The [benchmark results](../../benchmarks/README.md#helios-comparison) separate server startup, generation and OpenCode task time.

I also tested [Qwen Q3 and OxCoder Q4](../../benchmarks/phaethon.md) as alternatives for Phaethon. Both downloads passed SHA-256 verification.

## Larger model trial

[Qwen3.6 35B A3B](../../benchmarks/qwen36.md) passed all 32 coding checks on its first attempt. Available RAM fell to 181 MiB. I dropped Athena and removed the 35B weights. Phaethon stays on 9B Q4. I removed the OxCoder weights after the comparison.

## Inline autocomplete

I kept autocomplete off during the tests. A completion request on each keystroke could interrupt the active assistant or compete for graphics memory. I plan to test [llama.vscode](https://github.com/ggml-org/llama.vscode) separately with Qwen2.5-Coder 1.5B.
