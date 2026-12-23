# Hermes

Hermes is my Asus laptop. I run T3 Code and OpenCode in Debian under Windows Subsystem for Linux, while Windows runs Everything, WizTree, and the local model runtimes. Follow the [recovery guide](recovery.md) to rebuild Hermes after a Windows reset with the PowerShell bootstrap.

| Component | Setup |
| --- | --- |
| Processor | Intel Core Ultra 5 228V |
| Graphics | Intel Arc 130V integrated graphics |
| Neural processor | Intel AI Boost runs [Aethalides](../../projects/pan/README.md#aethalides) on demand |
| Memory | 32 GB shared between the processor and graphics |
| Linux environment | Debian on WSL 2, capped at 16 GB RAM |
| Networking | WSL 2 network address translation |

[Pan](../../projects/pan/README.md) runs Qwen3.5 4B on Windows so llama.cpp can use the Intel Vulkan driver directly. The [Windows and WSL notes](../../setup/windows-wsl.md) explain how the two environments communicate.
