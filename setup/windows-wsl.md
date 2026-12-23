# Windows and WSL on Hermes

On [Hermes](../devices/hermes/README.md), I keep project files in Debian under Windows Subsystem for Linux. Windows runs programs that need the Windows file index or the Intel graphics driver.

The [Pan launcher](../projects/pan/bin/pan) invokes Windows PowerShell from WSL. The [Windows controller](../projects/pan/windows/pan.ps1) verifies that the Linux default gateway matches the Windows WSL virtual adapter before starting `llama-server.exe`. Once the server responds, the launcher writes the endpoint to `~/.config/pan/base-url`.

This setup requires WSL 2 network address translation. I have not tested it with mirrored networking.
