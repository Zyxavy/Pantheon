# Rebuild Atlas on Windows 11

Run [bootstrap.ps1](../../bootstrap.ps1) from a trusted checkout on an x64 Windows 11 desktop. The [Atlas profile](profile.json) targets 16 GB of DDR3 RAM, an Intel Core i5-2500K (4 cores, AVX1), a GT 710 (unused for inference), a 120 GB system SSD (`C:`), and a 1 TB data HDD (`D:`). Read the scripts before running them because they install packages from WinGet, npm, Git, and upstream HTTPS sources whose versions can change over time.

## First run

1. Install Windows updates and App Installer for WinGet. If Git is unavailable, extract the repository ZIP outside any synced personal folders.
2. Open Windows PowerShell in the repository root as your regular user and preview the setup:

   ```powershell
   powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\bootstrap.ps1 -Device Atlas -Audit
   ```

3. Run the bootstrap from PowerShell:

   ```powershell
   powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\bootstrap.ps1 -Device Atlas
   ```

4. Open a fresh Windows Terminal window, then rerun `-Audit` with the same options. Review missing commands or preserved configurations, fix any reported errors, and rerun. The bootstrap registers no sign-in task and triggers no automatic reboot.

On an existing machine, start with `-Audit` or `-WhatIf` and keep a private backup first. There is no automatic rollback.

## Module options

Append these switches to the PowerShell command above.

| Option | Scope |
| --- | --- |
| `-Minimal` | Git, GitHub CLI, Windows Terminal, data folders, and cache environment variables |
| Default | Minimal plus VS Code with 5 extensions, WizTree, Node.js LTS, Python, uv, OpenCode CLI and Desktop, Everything, and desktop |
| `-DesktopOnly` | YASB, komorebi, whkd, and shared desktop templates without development tools |
| `-Minimal -Include Desktop` | Minimal plus desktop |
| `-Include Models` | Pinned CPU x64 llama.cpp b13683 (`ggml-cpu-sandybridge.dll`), Maia (`Qwen3.5-2B-Q4_K_M`), Hyas (`LFM3-1.7B-Q4_K_M`), Calypso (`embeddinggemma-300M-Q8_0` and `bge-reranker-v2-m3-Q4_K_M`), Aegle (`rapidocr-onnxruntime` + `pypdfium2` venv), Everything CLI (`es.exe`), local server key, starter profiles, launchers, and tool-filter plugin |
| `-Include Utilities` | Zen Browser, LocalSend, and FFmpeg |
| `-Include Skills` | Shared [Pantheon fleet skill](../../skills/pantheon/SKILL.md) plus four public skills from a [pinned revision](../../provisioning/skills.ps1) |
| `-Full` | Default plus Models, Utilities, and Skills |

After installing Models, follow the [Atlas setup guide](../../setup/atlas.md) to verify `maia status`, `hyas status`, `calypso`, and `aegle`. Local model servers stay off until you start them.

## Desktop

Atlas stores its own sanitized YASB, komorebi, and whkd templates under [devices/atlas/desktop/](desktop/) along with [29 wallpapers](desktop/wallpapers/). I do not own any of these wallpapers; see [desktop/wallpapers/README.md](desktop/wallpapers/README.md) for credits and removal requests.

| Template | Default Windows destination |
| --- | --- |
| [Bar](desktop/config.yaml) and [theme](desktop/styles.css) | `%USERPROFILE%\.config\yasb\` |
| [Window manager](desktop/komorebi.json) | `%USERPROFILE%\komorebi.json` |
| [Shortcuts](desktop/whkdrc) | `%USERPROFILE%\.config\whkdrc` |
| [Wallpapers](desktop/wallpapers/) | `%USERPROFILE%\Pictures\wallpapers\` |

## Storage layout

Because `C:` is a 120 GB SSD, Atlas stores models, package caches, and repositories on `D:\` by default (falling back to `%USERPROFILE%` when `D:\` is absent). Pass `-DataRoot` or `-ModelRoot` with an absolute Windows path to override the default layout.

| Path | Purpose |
| --- | --- |
| `$DataRoot\Projects` | Git checkouts |
| `$DataRoot\.pip-cache`, `.uv-cache`, `.npm-cache` | Package caches wired to `PIP_CACHE_DIR`, `UV_CACHE_DIR`, and global npm config |
| `$ModelRoot` | CPU llama.cpp runtime, Maia 2B, Hyas 1.7B, Calypso RAG models, Aegle ONNX OCR venv, Everything CLI, `bin` launchers, `state`, and OpenCode plugin |

Windows warns below 20 GiB free on `C:` or 80 GiB free on `D:`, and `-Include Models` requires at least 6 GiB free on the data drive.

## Finish privately

Restore personal projects from remotes or backups. Configure Git `user.name` and `user.email`, SSH keys, and provider logins for GitHub CLI, T3 Code, OpenCode, Codex, and Antigravity. Re-pair T3 Connect so Atlas can hand off heavier workloads to Helios or Hermes, add web-search API keys if needed, and add Windows Defender exclusions for `$ModelRoot`.
