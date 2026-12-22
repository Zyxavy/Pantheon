# Pantheon

I use T3 Code on three computers and connect them with T3 Connect. This repository documents how I configure each machine, which tools they share, and which local models I test.

## Devices

I name each assistant after a child of the figure its device is named for. [Circe](https://www.theoi.com/Titan/Kirke.html) and [Phaethon](https://www.theoi.com/Titan/Phaethon.html) are children of Helios. For Hermes, I follow the tradition that names him as [Pan's father](https://www.theoi.com/Georgikos/Pan.html). I named Pan's search helper after [Aethalides](https://www.theoi.com/Olympios/HermesFavour.html), the herald who received an enduring memory from his father Hermes. The names stay the same when I change models.

| Device | Hardware | Local assistants |
| --- | --- | --- |
| [Atlas](devices/atlas/README.md) | 16GB RAM, i5-2500k, GT710 | No model selected |
| [Helios](devices/helios/README.md) | 24 GB RAM, Core i5-13500HX, RTX 4050 Laptop GPU (6 GB) | [Circe](projects/circe/README.md) with Qwen3.5 4B and [Phaethon](projects/phaethon/README.md) with Qwen3.5 9B |
| [Hermes](devices/hermes/README.md) | 31GB RAM, Intel Core Ultra 5, Intel Arc | [Pan](projects/pan/README.md) and [Aethalides](projects/pan/README.md#aethalides) |

## Shared setup

I use [T3 Code](setup/t3-code.md) to run [OpenCode](tools/opencode.md), [Codex](tools/codex.md), and [Antigravity](tools/antigravity.md) on all three machines. [T3 Connect](setup/t3-connect.md) links the machines. The [Windows and WSL notes](setup/windows-wsl.md) cover the split between Windows programs and Linux tools on Hermes.

## What you can try

I tested Circe and Phaethon on Windows with llama.cpp and OpenCode. The [Helios setup guide](setup/helios.md) explains how I installed them. The [benchmarks](benchmarks/README.md#helios-comparison) cover generation speed and offline tasks.

The [Pan controller](projects/pan/README.md) starts and stops a Windows model server from a Linux terminal. On battery, Pan generated about 25 tokens per second on the Intel Arc 130V. The [Hermes benchmarks](benchmarks/pan.md) cover startup, memory and tool calls.

The device and tool pages are drafts. Each page distinguishes what I use today from what I still need to document. You can copy individual scripts under the [MIT license](LICENSE). Keep credentials, pairing codes, model files, and live configuration outside the repository.
