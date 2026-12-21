# Pantheon

I use T3 Code on three computers and connect them with T3 Connect. This repository documents how I configure each machine, which tools they share, and the local models I run on each machines.

## Devices

| Device | Hardware | Local AI plans |
| --- | --- | --- |
| [Atlas](devices/atlas/README.md) | 16GB RAM, i5-2500k, GT710 | No model selected |
| [Helios](devices/helios/README.md) | 24GB RAM, i5-13th~x, RTX 4050 6GB | [Eos](projects/eos/README.md) and [Apollo](projects/apollo/README.md) |
| [Hermes](devices/hermes/README.md) | 31GB RAM, Intel Core Ultra 5, Intel Arc | [Iris](projects/iris/README.md) |

## Shared setup

I use [T3 Code](setup/t3-code.md) to run [OpenCode](tools/opencode.md), [Codex](tools/codex.md), and [Antigravity](tools/antigravity.md) on all three machines. [T3 Connect](setup/t3-connect.md) links the machines. The [Windows and WSL notes](setup/windows-wsl.md) cover the split between Windows programs and Linux tools on Hermes.

## What you can try

The [Iris controller](projects/iris/README.md) starts and stops a Windows model server from a Linux terminal. I tested the controller with a temporary process. I have yet to run Qwen on Hermes or measure its [performance](benchmarks/README.md).

The device and tool pages are drafts. Each page distinguishes what I use today from what I still need to document. You can copy individual scripts under the [MIT license](LICENSE). Keep credentials, pairing codes, model files, and live configuration outside the repository.
