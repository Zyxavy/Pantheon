# Helios

Helios is my Acer laptop running Windows 11. I run [T3 Code](../../setup/t3-code.md) and OpenCode 2.5.1 directly on Windows.

| Component | Hardware |
| --- | --- |
| Processor | Intel Core i5-13500HX |
| Memory | 24 GB RAM |
| Dedicated graphics | NVIDIA GeForce RTX 4050 Laptop GPU with 6 GB VRAM |
| Integrated graphics | Intel UHD Graphics |

## Local assistants

I use [Circe](../../projects/circe/README.md) to search files and [Phaethon](../../projects/phaethon/README.md) to investigate small bugs. The [Windows setup guide](../../setup/helios.md) covers installation, download recovery, the local server, and the OpenCode launchers.
[Workflow D](../../setup/workflow-d.md) runs the desktop and Android checks. Use `workflow-d list` to see the installed suites.

I use [Circe](../../projects/circe/README.md) to find files and [Phaethon](../../projects/phaethon/README.md) to investigate small bugs. The [Windows setup guide](../../setup/helios.md) covers installation, download recovery, the local server and the OpenCode launchers.

| Assistant | Model | File size |
| --- | --- | ---: |
| Circe | [Qwen3.5 4B Q4_K_M](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/tree/main) | 2.74 GB |
| Phaethon | [Qwen3.5 9B Q4_K_M](https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/tree/main) | 5.68 GB |

Circe uses the same 4B model as [Pan on Hermes](../../projects/pan/SPEC.md). I chose 9B for Phaethon because [Qwen reports](https://huggingface.co/Qwen/Qwen3.5-4B) stronger tool selection and coding scores at 9B, though loading 9B takes longer for short tasks. See the [Helios benchmarks](../../benchmarks/README.md#helios-comparison) for startup, generation, and task times.

## Retired model trials

- I compared [Qwen3.5 9B Q3_K_M and OxCoder 9B Q4_K_M](../../benchmarks/phaethon.md) against Qwen Q4 for Phaethon, then removed both alternative weights and kept Q4.
- I tested [Qwen3.6 35B A3B](../../benchmarks/qwen36.md) under the name Athena. It passed all 32 coding checks on its first attempt, but available RAM fell to 181 MiB. I dropped Athena and deleted the 35B weights.

## Inline autocomplete

Autocomplete stayed off during testing so keystroke completions would not compete for graphics memory or interrupt an active assistant. I plan to test [llama.vscode](https://github.com/ggml-org/llama.vscode) separately with Qwen2.5-Coder 1.5B.
