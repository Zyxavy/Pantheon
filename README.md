# Pantheon

I use T3 Code on three computers and connect them with T3 Connect. This repository documents how I configure each machine, which tools they share, and which local models I test. AI coding agents working in this repository can start at [for-agents/AGENTS.md](for-agents/AGENTS.md).

## Devices

| Device | Hardware | Local assistants |
| --- | --- | --- |
| [Atlas](devices/atlas/README.md) | 16 GB DDR3 RAM, Intel Core i5-2500K, GT 710 | Maia (Qwen3.5 2B), Hyas (LFM3 1.7B), Calypso (RAG), and Aegle (OCR) |
| [Helios](devices/helios/README.md) | 24 GB RAM, Intel Core i5-13500HX, RTX 4050 Laptop GPU with 6 GB VRAM | [Circe](projects/circe/README.md) with Qwen3.5 4B and [Phaethon](projects/phaethon/README.md) with Qwen3.5 9B |
| [Hermes](devices/hermes/README.md) | 32 GB shared RAM, Intel Core Ultra 5 228V, Intel Arc 130V | [Pan](projects/pan/README.md) with Qwen3.5 4B and [Aethalides](projects/pan/README.md#aethalides) with MiniLM |

## Shared setup

I use [T3 Code](setup/t3-code.md) to run [OpenCode](tools/opencode.md), [Codex](tools/codex.md), and [Antigravity](tools/antigravity.md) on all three machines. [T3 Connect](setup/t3-connect.md) links the machines. The [Windows and WSL notes](setup/windows-wsl.md) describe how Windows programs and Linux tools communicate on Hermes.

## What you can try

- **Atlas local specialists.** Follow the [Atlas setup guide](setup/atlas.md) to run Maia, Hyas, Calypso, and Aegle on Windows CPU with `llama.cpp` and ONNX Runtime. See the [Atlas benchmarks](benchmarks/atlas.md) for Sandy Bridge throughput and specialist latency.
- **Atlas Windows recovery.** Use [bootstrap.ps1](bootstrap.ps1) with `-Device Atlas` and the [Atlas recovery guide](devices/atlas/recovery.md) to restore native Windows tools, shared desktop configurations, and CPU-only local specialists.
- **Helios local models.** Follow the [Helios setup guide](setup/helios.md) to run Circe and Phaethon on Windows with llama.cpp and OpenCode. See the [Helios benchmarks](benchmarks/README.md#helios-comparison) for generation speed and offline tasks.
- **Hermes local assistant.** Use the [Pan controller](projects/pan/README.md) to manage a Windows llama.cpp server from Debian WSL. On battery, Pan generated about 25 tokens per second on the Intel Arc 130V. See the [Hermes benchmarks](benchmarks/pan.md) for latency, memory, NPU ranking, and tool reliability.
- **Hermes Windows recovery.** Use [bootstrap.ps1](bootstrap.ps1) and the [Hermes recovery guide](devices/hermes/recovery.md) to restore WSL 2, Debian, desktop tools, and optional SDKs.
- **Helios Windows recovery.** Use [bootstrap.ps1](bootstrap.ps1) with `-Device Helios` and the [Helios recovery guide](devices/helios/recovery.md) to restore native Windows development tools, shared desktop configurations, CUDA local models, Chariot, and optional Android or Flutter SDKs.
[Chariot](setup/chariot.md) runs named test suites on Helios. Circe searches project documentation and Phaethon diagnoses failures. The guide covers adding a project and using the shared skill in T3 Code.

I tested Circe and Phaethon on Windows with llama.cpp and OpenCode. The [Helios setup guide](setup/helios.md) explains how I installed them. The [benchmarks](benchmarks/README.md#helios-comparison) cover generation speed and offline tasks.

Several device and tool pages remain drafts. Each page separates what I run today from what still needs documentation. You can reuse scripts under the [MIT license](LICENSE), excluding third-party wallpapers. Keep credentials, pairing codes, model files, and live configurations outside this repository.
