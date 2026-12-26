# Rebuild Helios on Windows 11

Run [bootstrap.ps1](../../bootstrap.ps1) from a trusted checkout on an x64 Windows 11 laptop. The [Helios profile](profile.json) targets 24 GB of RAM, an NVIDIA RTX 4050 Laptop GPU with 6 GB of VRAM, and two 500 GB drives, `C:` and `D:`. Read the scripts before running them because they install packages from WinGet, npm, Cargo, Git, and upstream HTTPS sources whose versions can change over time.

## First run

1. Install Windows updates, the NVIDIA graphics driver, and App Installer for WinGet. If Git is unavailable, extract the repository ZIP outside any synced personal folders.
2. Open Windows PowerShell in the repository root as your regular user and preview the setup. Preview mode checks files, directories, and commands without running installers and lists selected WinGet IDs without querying sources.

   ```powershell
   powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\bootstrap.ps1 -Device Helios -Audit
   ```

3. Run the bootstrap from PowerShell. The execution policy override applies only to that process.

   ```powershell
   powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\bootstrap.ps1 -Device Helios
   ```

4. Open a fresh Windows Terminal window, then rerun `-Audit` with the same options. Review missing commands or preserved configurations, fix any reported errors, and rerun. The bootstrap registers no sign-in task and triggers no automatic reboot.

On an existing machine, start with `-Audit` or `-WhatIf` and keep a private backup first. There is no automatic rollback.

## Module options

Append these switches to the PowerShell command above.

| Option | Scope |
| --- | --- |
| `-Minimal` | Git, GitHub CLI, Windows Terminal, data folders, and cache environment variables |
| Default | Minimal plus VS Code with 11 extensions, WizTree, Node.js LTS, Python, uv, Rustup, WinLibs, LLVM, VS 2022 Build Tools, OpenCode CLI and Desktop, Everything, Poppler, `cargo-deny`, and desktop |
| `-DesktopOnly` | YASB, komorebi, whkd, and shared desktop templates without development tools |
| `-Minimal -Include Desktop` | Minimal plus desktop |
| `-Include Models` | Pinned CUDA 12.4 llama.cpp b13597, Circe 4B (`Q4_K_M` + `mmproj-BF16`), Phaethon 9B (`IQ4_XS`), CPU `Qwen3-Embedding-0.6B`, Whisper STT, GLM-OCR, Everything CLI, `chariot-search.exe`, `chariot-fast.exe`, local server key, starter profiles, launchers, tool-filter plugin, shared `pantheon` skill, and Chariot |
| `-Include Android` | Eclipse Temurin JDK 17, Android command-line tools, emulator, platforms 35 and 36, build tools 34 to 36, NDK 28, and Android 35 system image |
| `-Include Flutter` | Stable Flutter SDK cloned under `$DataRoot\dev\flutter` and added to user PATH |
| `-Include Utilities` | Zen Browser, LocalSend, FFmpeg, eSpeak NG, Cloudflare Warp, and OpenVPN Connect |
| `-Include Skills` | Shared [Pantheon fleet skill](../../skills/pantheon/SKILL.md) plus four public skills from a [pinned revision](../../provisioning/skills.ps1) |
| `-Full` | Default plus Models, Android, Flutter, Utilities, and Skills |

To combine modules in a PowerShell session that permits local scripts, run `& .\bootstrap.ps1 -Device Helios -Include Models,Android`. Android prompts for license acceptance. Model and Android archive downloads verify SHA-256 digests. After installing Models, follow the [Helios setup guide](../../setup/helios.md) and [Chariot guide](../../setup/chariot.md) to verify `circe status`, `phaethon status`, and `chariot run smoke --no-ai`. Local model servers stay off until you start them.

## Desktop

Helios installs the exact same [desktop templates](../hermes/desktop/) as Hermes so both laptops share one YASB bar, one stylesheet, one komorebi layout, one whkd keymap, and the same 16 wallpapers.

| Template | Default Windows destination |
| --- | --- |
| [Bar](../hermes/desktop/config.yaml) and [theme](../hermes/desktop/styles.css) | `%USERPROFILE%\.config\yasb\` |
| [Window manager](../hermes/desktop/komorebi.json) | `%USERPROFILE%\komorebi.json` |
| [Shortcuts](../hermes/desktop/whkdrc) | `%USERPROFILE%\.config\whkdrc` |
| [Wallpapers](../hermes/desktop/wallpapers/) | `%USERPROFILE%\Pictures\wallpapers\` |

The installer honors `YASB_CONFIG_HOME`, `KOMOREBI_CONFIG_HOME`, and `WHKD_CONFIG_HOME`, and accepts `-WallpaperDirectory` with an absolute Windows path. It preserves existing files individually and marks differing files `[keep]`. Start the desktop from a non-elevated PowerShell window when the apps are stopped:

```powershell
komorebic check
komorebic start --whkd
yasbc start
```

### Optional local-model hotkeys and status widget

The shared desktop templates stay device-neutral so Helios and Hermes keep identical defaults. To add local-model controls privately in `%USERPROFILE%\.config\whkdrc` and `%USERPROFILE%\.config\yasb\config.yaml` (outside this repository):

- **`whkdrc` toggles:** add `alt + shift + c : circe toggle`, `alt + shift + x : phaethon toggle`, and `alt + shift + z : chariot research --stop-embed`.
- **YASB status widget:** poll `chariot status --compact` on a 5-second interval in a `yasb.custom.CustomWidget` (`AI: off`, `AI: circe`, or `AI: circe+embed`) without waking sleeping models.

## Storage layout

By default, Helios stores large directories on `D:\` when that drive exists and falls back to `%USERPROFILE%` otherwise. Pass `-DataRoot` or `-ModelRoot` with an absolute Windows path to override the default layout.

| Path | Purpose |
| --- | --- |
| `$DataRoot\Projects` | Git checkouts |
| `$DataRoot\dev` | Android SDK under `dev\Android\Sdk` and Flutter under `dev\flutter` |
| `$DataRoot\.pip-cache`, `.uv-cache`, `.npm-cache` | Package caches wired to `PIP_CACHE_DIR`, `UV_CACHE_DIR`, and global npm config |
| `$ModelRoot` | CUDA llama.cpp runtime, Circe 4B + `mmproj`, Phaethon 9B `IQ4_XS`, CPU embeddings, Whisper, GLM-OCR, Everything CLI, `bin` launchers, `state`, OpenCode plugin, and Chariot |

Windows warns below 80 GiB of free space on the system drive or data drive, and `-Include Models` requires at least 15 GiB free on the data drive.

## Finish privately

Restore personal projects from remotes or backups. Configure Git `user.name` and `user.email`, SSH keys, and provider logins for GitHub CLI, T3 Code, OpenCode, Codex, Claude Code, and Antigravity. Re-pair T3 Connect, add web-search API keys (`TAVILY_API_KEY`, `EXA_API_KEY`, `FIRECRAWL_API_KEY`), and restore private skills and Chariot suites outside this checkout. Install vendor and personal software such as PredatorSense, DaVinci Resolve, Cisco Packet Tracer, Steam, and Discord manually.

## Test without reinstalling

Run `powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tests\helios.ps1` in Windows from the repository root. The test uses temporary directories and mocks WinGet. Test a full reinstall on a disposable Windows installation before relying on it for disaster recovery.
