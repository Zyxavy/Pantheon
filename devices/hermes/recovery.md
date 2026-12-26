# Rebuild Hermes on Windows 11

Run [bootstrap.ps1](../../bootstrap.ps1) from a trusted checkout on an x64 Windows 11 laptop. The [Hermes profile](profile.json) targets 32 GB of shared RAM and a 500 GB SSD. Read the scripts before running them because they install packages from WinGet, Debian, npm, and upstream HTTPS sources whose versions can change over time.

## First run

1. Install Windows updates, the laptop graphics drivers, and App Installer for WinGet. Enable hardware virtualization if needed. If Git is unavailable, extract the repository ZIP outside any synced personal folders.
2. Open Windows PowerShell in the repository root as your regular user and preview the setup. Preview mode checks files and commands without running installers and lists selected WinGet IDs without querying sources. If Debian is already installed, previewing can start it.

   ```powershell
   powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\bootstrap.ps1 -Device Hermes -Audit
   ```

3. Run the bootstrap as administrator for the first WSL installation. The execution policy override applies only to that process. If Windows asks for a reboot, restart, open Debian, and create a regular Linux user. Then rerun the same command from a normal PowerShell window and enter the Linux password when sudo prompts.

   ```powershell
   powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\bootstrap.ps1 -Device Hermes
   ```

4. Open a fresh Debian terminal and a fresh Windows terminal, then rerun `-Audit` with the same options. Review missing commands or preserved configurations, fix any reported errors, and rerun. The bootstrap registers no sign-in task and triggers no automatic reboot.

On an existing machine, start with `-Audit` or `-WhatIf` and keep a private backup first. There is no automatic rollback.

## Module options

Append these switches to the PowerShell command above.

| Option | Scope |
| --- | --- |
| `-Minimal` | WSL 2, Debian, Git, base packages, directories, and shell setup |
| Default | Minimal plus Windows Terminal, VS Code, Everything, WizTree, desktop, development, and agent tools |
| `-DesktopOnly` | YASB, komorebi, whkd, and their templates without WSL |
| `-Minimal -Include Desktop` | Minimal plus desktop |
| `-Include Android` | OpenJDK 21, Android command-line tools, platforms and build tools 36 and 37, and NDK 27 and 29 |
| `-Include Pan` | Pinned Windows Vulkan runtime, Qwen3.5 4B model, local key, Linux launcher, `pan-search` Rust MCP binary, and `aethalides.py` sync (pass `-IncludeVision` to `provisioning/pan.ps1` only if you want local screenshot checks instead of offloading to Helios) |
| `-Include Skills` | Shared [Pantheon fleet skill](../../skills/pantheon/SKILL.md) plus four public skills from a [pinned revision](../../provisioning/skills.sh) |
| `-Full` | Default plus Android, Pan, and Skills |

To combine modules in a PowerShell session that permits local scripts, run `& .\bootstrap.ps1 -Include Android,Pan`. Android prompts for license acceptance. Pan downloads verify SHA-256 digests. After installing Pan, check the Intel graphics driver and follow the [Pan setup guide](../../projects/pan/SPEC.md#2-install-the-windows-side) for search tools, permissions, and agent setup. Pan stays off until you start it.

## Desktop

The [desktop templates](desktop/) configure a 36-pixel top bar with workspace buttons, layout, tasks, search, clock, media, CPU, RAM, volume, and tray. Two monitor slots each get BSP, Grid, and Ultrawide Vertical Stack workspaces. The theme uses built-in Windows fonts and omits custom commands, application rules, and the audio visualizer.

The installer copies [16 wallpapers](desktop/wallpapers/) into `%USERPROFILE%\Pictures\wallpapers`, including 14 third-party images and two AI-generated images, [Folds](desktop/wallpapers/folds.png) and [Transit](desktop/wallpapers/transit.png). It preserves existing files and leaves the current Windows background unchanged. Left-click **Walls** in YASB to open the gallery or right-click to switch wallpapers. Automatic rotation is off. Artists and rights holders can [request credit or removal](desktop/wallpapers/README.md#credits-and-removal-requests) for the 14 third-party images.

Restore personal wallpapers from a private backup. Pass `-WallpaperDirectory` with an absolute Windows path to use another folder on first install. If YASB is already configured, merge the `wallpapers` widget manually and keep edited configs outside the repository.

| Template | Default Windows destination |
| --- | --- |
| [Bar](desktop/config.yaml) and [theme](desktop/styles.css) | `%USERPROFILE%\.config\yasb\` |
| [Window manager](desktop/komorebi.json) | `%USERPROFILE%\komorebi.json` |
| [Shortcuts](desktop/whkdrc) | `%USERPROFILE%\.config\whkdrc` |

The installer honors `YASB_CONFIG_HOME`, `KOMOREBI_CONFIG_HOME`, and `WHKD_CONFIG_HOME`. It preserves existing files individually and marks differing files `[keep]`. Start the desktop from a non-elevated PowerShell window when the apps are stopped:

```powershell
komorebic check
komorebic start --whkd
yasbc start
```

Key bindings use `Alt+H/J/K/L` to focus windows, add `Shift` to move them, `Alt+1/2/3` to switch workspaces, add `Shift` to send a window, `Alt+T` to toggle floating, `Alt+Shift+F` for monocle mode, and `Alt+P` to pause tiling.

### Optional Pan hotkey and status widget

The shared desktop templates stay device-neutral across machines. To add Pan controls privately in `%USERPROFILE%\.config\whkdrc` and `%USERPROFILE%\.config\yasb\config.yaml`:

- **`whkdrc` toggle:** add `alt + shift + g : wsl.exe -d Debian -- bash -lc "pan toggle"` (or the full path to `~/.local/bin/pan toggle`, since `wsl.exe --` skips `~/.profile`).
- **YASB status widget:** poll `%LOCALAPPDATA%\Pan\control\pan-status.exe --compact` (built from [projects/pan-status](../../projects/pan-status/src/main.rs)) or `powershell.exe -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File "<LOCALAPPDATA>\Pan\control\pan.ps1" status-compact local` in a `yasb.custom.CustomWidget` (`Pan: on` or `Pan: off`) with `use_shell: true` and `return_format: "string"`, and bind `on_left` to `exec wsl.exe -d Debian -- bash -lc "pan toggle"` (or your absolute `~/.local/bin/pan toggle`).

## Debian and storage

The [WSL template](wslconfig) caps memory at 16 GB, sets 4 GB of swap, enables NAT networking, and leaves all logical processors available across all WSL 2 distributions. Existing `.wslconfig` settings win. Check `wsl --list --verbose` for Debian version 2, and save work before running `wsl --shutdown` to apply changes. Pan requires NAT and Windows PATH interop.

Store projects in Debian under `~/projects/{personal,work,open-source,experiments,sandbox}`, temporary files in `~/scratch`, and Windows transfer folders in `~/shared`. Windows warns below 80 GiB of free space. Check host free space before large downloads because Debian's virtual disk can report more free space than the SSD holds. To reclaim deleted Linux build caches on the 500 GB SSD automatically, enable sparse mode once from an elevated Windows terminal after running `wsl --shutdown`:

```powershell
wsl --manage Debian --set-sparse true
```

The shell hook loads [portable defaults](../../provisioning/shell.sh) from `~/.config/pantheon/shell.sh` and preserves existing startup files. Development installs include fnm with Node 24, pnpm, Python, uv, Rust, build tools, GitHub CLI, T3, OpenCode, Codex, and Antigravity. New Android installs go under `~/Android/Sdk`, and existing SDKs under `~/Android` are recognized.

## Finish privately

Restore personal projects from remotes or backups. Configure Git identity, sign into each provider, link Hermes to Helios via [T3 Connect](../../setup/t3-connect.md) (`approval-required`) so Hermes can skip `-Include Android` and heavy models on its 500 GB SSD, register `pan-search` in T3 Code via `t3_mcp_server_update`, and review MCP permissions locally. Keep credentials, custom skills, agent settings, sessions, and backups outside this checkout. The audit flags common credential patterns without printing values, and it cannot certify a file as safe to publish.

## Test without reinstalling

Run `bash tests/hermes.sh` in Debian WSL and `powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tests\hermes.ps1` in Windows from the repository root. Both tests use temporary directories and mock package installation. Test a full reinstall on a disposable Windows installation before relying on it for disaster recovery.
