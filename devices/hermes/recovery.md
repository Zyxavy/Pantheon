# Rebuild Hermes on Windows 11

Use [bootstrap.ps1](../../bootstrap.ps1) from a trusted checkout on an x64 Windows 11 laptop. The [profile](profile.json) targets 32 GB shared RAM and a 500 GB SSD. Read the scripts before running them. They install software from WinGet, Debian, npm and upstream HTTPS installers. Most versions follow those sources, so two installs can differ.

## First run

1. Install Windows updates, the laptop's graphics drivers and App Installer (WinGet). Enable hardware virtualization if necessary. Download and extract the repository ZIP if Git is unavailable. Keep the extracted folder outside any synced personal documents.
2. Open Windows PowerShell in the repository root under your usual account. Preview the setup. If Debian is installed, this can start it. The preview checks files and commands without invoking installers. It lists selected WinGet IDs without querying package sources.

   ```powershell
   powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\bootstrap.ps1 -Device Hermes -Audit
   ```

3. Run the following command as administrator for the first WSL installation. The execution policy override lasts only for this process. If Windows requests a reboot, restart, open Debian and create a regular Linux user. Rerun the same command from a normal PowerShell window once Debian is ready. Enter the Linux password when sudo prompts.

   ```powershell
   powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\bootstrap.ps1 -Device Hermes
   ```

4. Open a fresh Debian terminal and a fresh Windows terminal. Run the audit again with the same module options. Review any missing commands or preserved configurations. If a stage failed, correct the reported problem and rerun. No sign-in task or automatic reboot is registered.

On a working machine, start with `-Audit` or `-WhatIf`. Installation can add applications, update Debian package indexes and requested packages, append shell hooks and run upstream installers. Use a private backup before applying it to an existing setup. There is no automatic rollback.

## Choose what to restore

Append these options to the PowerShell command above.

| Option | Scope |
| --- | --- |
| `-Minimal` | WSL 2, Debian, Git, basic packages, directories and shell initialization |
| No option | Minimal plus Windows Terminal, VS Code, Everything, WizTree, desktop, development and agent tools |
| `-DesktopOnly` | YASB, komorebi, whkd and their templates, without WSL |
| `-Minimal -Include Desktop` | Core and desktop together |
| `-Include Android` | Add OpenJDK 21, Android command-line tools, platforms and build tools 36 and 37, NDK 27 and 29 |
| `-Include Pan` | Add the pinned Windows Vulkan runtime, Qwen3.5 4B model, local key and Linux launcher |
| `-Include Skills` | Add four public skills from a [pinned revision](../../provisioning/skills.sh) |
| `-Full` | Default plus Android, Pan and Skills |

To combine optional modules in a PowerShell session that permits local scripts, use `& .\bootstrap.ps1 -Include Android,Pan`. Android prompts for licenses. The Pan downloads are checked against SHA-256 hashes. Verify the Intel driver and follow the [Pan guide](../../projects/pan/SPEC.md#2-install-the-windows-side) for additional search tools, permissions and agent integration. Pan stays off until you start it.

## Desktop

The [desktop templates](desktop/) use a 36-pixel top bar with workspace buttons, layout, tasks, search, clock, media, CPU, RAM, volume and tray. Each of two monitor slots has BSP, Grid and Ultrawide Vertical Stack workspaces. The theme uses Windows fonts. It omits custom commands, application rules and the audio visualizer.

The installer adds [16 wallpapers](desktop/wallpapers/) to `%USERPROFILE%\Pictures\wallpapers`. The collection includes 14 images from Hermes and two AI-generated images, [Folds](desktop/wallpapers/folds.png) and [Transit](desktop/wallpapers/transit.png). It keeps existing files and leaves the current Windows background alone. Left-click **Walls** to open the YASB gallery. Right-click to change the wallpaper. Automatic rotation is off.

We claim no ownership of the 14 third-party wallpapers. All credit goes to the original artists. Artists and rights holders can [request credit or removal](desktop/wallpapers/README.md#credits-and-removal-requests).

Restore personal images into the same folder from a private backup. To choose another folder on first install, pass `-WallpaperDirectory` with an absolute Windows path. If YASB already has a configuration, merge the `wallpapers` widget into it and set `image_path` to your local folder. Keep that edited file outside the repository.

| Template | Default Windows destination |
| --- | --- |
| [Bar](desktop/config.yaml) and [theme](desktop/styles.css) | `%USERPROFILE%\.config\yasb\` |
| [Window manager](desktop/komorebi.json) | `%USERPROFILE%\komorebi.json` |
| [Shortcuts](desktop/whkdrc) | `%USERPROFILE%\.config\whkdrc` |

The installer honors YASB_CONFIG_HOME, KOMOREBI_CONFIG_HOME and WHKD_CONFIG_HOME when set. Existing files are preserved individually. Compare files marked `[keep]` before mixing an existing bar with a new stylesheet. Save private customizations outside this repository.

Start the desktop from a new, non-elevated PowerShell session when the apps are stopped.

```powershell
komorebic check
komorebic start --whkd
yasbc start
```

Use Alt+H/J/K/L to focus and add Shift to move. Alt+1/2/3 selects a workspace. Add Shift to send the window there. Alt+T toggles floating, Alt+Shift+F toggles monocle and Alt+P pauses tiling. The bootstrap leaves Windows taskbar preferences, existing processes and autostart alone.

## Debian and storage

The [WSL template](wslconfig) sets a 16 GB memory ceiling, 4 GB swap and NAT. All logical processors remain available. This file affects all WSL 2 distributions. Existing settings win. Check `wsl --list --verbose` for Debian version 2. If you change WSL settings, save work in all distributions before running `wsl --shutdown` and reopening Debian. Pan expects NAT and Windows PATH interoperability.

Keep sources in Debian under `~/projects/{personal,work,open-source,experiments,sandbox}`. Use `~/scratch` for temporary files and `~/shared` for Windows Incoming and Outgoing folders. Existing repositories stay in place. The Windows drive warning threshold is 80 GiB. Check host free space before large downloads, since Debian's virtual disk can report more capacity than the SSD.

The shell hook loads [portable defaults](../../provisioning/shell.sh) from `~/.config/pantheon/shell.sh`. It preserves linked startup files and existing custom defaults. Add the hook manually to a linked profile if needed. Development installs include fnm with Node 24, pnpm, Python, uv, Rust, build tools, GitHub CLI, T3, OpenCode, Codex and Antigravity. New Android installs use `~/Android/Sdk`. Existing SDKs directly under `~/Android` are recognized.

## Finish privately

Restore personal projects from their remotes or backups. Configure Git identity, sign into each provider, re-pair T3 Connect and review MCP permissions locally. The skills option covers four public packages only. Keep credentials, custom skills, agent settings, sessions and backups outside the checkout. The audit only flags common credential assignment patterns without showing their values. It cannot certify a file as safe to publish.

## Test without reinstalling

Run `bash tests/hermes.sh` from Debian WSL and `powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tests\hermes.ps1` from Windows in the repository root. Both use temporary destinations and stand-ins for package installation. Test a full reinstall on a disposable Windows installation before relying on it for disaster recovery.
