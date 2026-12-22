# Hermes

[Rebuild Hermes after a Windows reset](recovery.md) with the PowerShell bootstrap. The guide covers Debian, development tools, YASB, komorebi and optional downloads.

Hermes is the Asus laptop. I run T3 Code and OpenCode in Debian under Windows Subsystem for Linux. Windows runs Everything and WizTree.

| Component | Setup |
| --- | --- |
| Processor | Intel Core Ultra 5 228V |
| Graphics | Intel Arc 130V integrated graphics |
| Neural processor | Intel AI Boost runs [Aethalides](../../projects/pan/README.md#aethalides) on demand. |
| Memory | 32 GB shared by the processor and graphics |
| Linux environment | Debian on WSL 2, with about 16 GB available to the virtual machine |
| Networking | WSL uses network address translation. |

[Pan](../../projects/pan/README.md) runs Qwen3.5 4B on Windows so llama.cpp can use the Intel graphics driver directly. The [Windows and WSL notes](../../setup/windows-wsl.md) explain how the two environments communicate.
