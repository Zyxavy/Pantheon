# Windows and WSL on Hermes

On [Hermes](../devices/hermes/README.md), I keep my projects in Debian under Windows Subsystem for Linux. Windows runs the programs that need its file index or graphics driver.

The [Iris launcher](../projects/iris/bin/iris) calls Windows PowerShell from WSL. The [Windows controller](../projects/iris/windows/iris.ps1) checks that the Linux gateway matches the Windows virtual adapter before it starts the model server. The launcher writes the server address to `~/.config/iris/base-url` once the server responds.

This setup assumes WSL uses network address translation. I have yet to test it with mirrored networking.
