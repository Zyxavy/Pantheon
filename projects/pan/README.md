# Pan

Pan is the local assistant I plan to run on [Hermes](../../devices/hermes/README.md). The first task is to find a file in Windows Downloads by asking OpenCode in T3 Code.

## What works today

The [WSL command](bin/pan) and [Windows controller](windows/pan.ps1) manage a Windows llama.cpp process. I tested startup, repeated starts, shutdown, and a failed readiness check with a temporary process. I have yet to install Qwen or connect the file search tools.

## Try the controller

Use a WSL 2 terminal with Windows PowerShell available and WSL in its default network address translation mode. Run these commands at the root of your Pantheon checkout. The link command leaves any existing `pan` command in place.

```bash
mkdir -p "$HOME/.local/bin"
chmod +x projects/pan/bin/pan
ln -s "$PWD/projects/pan/bin/pan" "$HOME/.local/bin/pan"
"$HOME/.local/bin/pan" status
```

If `~/.local/bin` is on your path, you can run `pan` in any directory. Follow [section 2 of the specification](SPEC.md#2-install-the-windows-side) to install the Windows runtime, download the model, and create a private key before starting the server.

| Command | Effect |
| --- | --- |
| `pan on` | Starts the server or reuses the current process. |
| `pan status` | Checks the process without waking the model. |
| `pan toggle` | Starts the server if it is off and stops it if it is on. |
| `pan off` | Stops the managed process and interrupts any active reply. |

The controller copies its PowerShell script into `%LOCALAPPDATA%\\Pan\\control`. Keep the checkout in place while you use the link. The controller does not download models or install a startup service.
