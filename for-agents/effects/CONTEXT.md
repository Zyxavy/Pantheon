# Change-impact index

Open the listed cards before modifying any area below. If a card and this index disagree, fix the card first.

## Forward impact inside Pantheon

| If you change | Open these cards first | Also run |
| --- | --- | --- |
| `projects/pan/src/main.rs` | [Pan search MCP](../objects/infrastructure/pan-search-mcp.md), [Pan search and rank](../processes/pan-search-and-rank.md), [Pan](../objects/assistants/pan.md) | `cargo test --release --locked`, rebuild `$HOME/.local/share/pan/bin/pan-search`, `smoke.py` |
| `projects/pan/aethalides.py` | [Aethalides](../objects/assistants/aethalides.md), [Pan search and rank](../processes/pan-search-and-rank.md) | Copy to `%LOCALAPPDATA%\Pan\Aethalides\`, run `smoke.py --rank` |
| `projects/pan/opencode/pan-tools.mjs` | [Pan tools plugin](../objects/infrastructure/pan-tools-plugin.md), [Pan](../objects/assistants/pan.md) | `node --test projects/pan/tests/pan-tools.test.mjs`, update `~/Pan/.opencode/plugins/pan-tools.js` |
| `projects/pan/bin/pan` or `windows/pan.ps1` | [Pan](../objects/assistants/pan.md), [Pan server lifecycle](../processes/pan-server-lifecycle.md) | Verify `pan status`, `pan on`, `pan off` |
| `devices/helios/bin/*`, `devices/helios/opencode/*`, `devices/helios/chariot/*`, or `setup/helios.md` | [Helios](../objects/devices/helios.md), [Circe](../objects/assistants/circe.md), [Phaethon](../objects/assistants/phaethon.md), [Helios model switch](../processes/helios-model-switch.md) | `node --test devices/helios/tests/helios-tools.test.mjs devices/helios/tests/chariot.test.cjs`, copy updated scripts to `$ModelRoot\bin\`, `$ModelRoot\chariot\`, and `$ModelRoot\.opencode\plugins\` on Helios |
| `projects/chariot-search/src/main.rs` | [Helios](../objects/devices/helios.md) | `cargo fmt --check`, `cargo clippy --locked --release --all-targets -- -D warnings`, `cargo test --locked --release`, rebuild `$ModelRoot\chariot\chariot-search.exe` |
| `projects/chariot-cli/src/main.rs` | [Helios](../objects/devices/helios.md) | `cargo test --manifest-path projects/chariot-cli/Cargo.toml`, rebuild `$ModelRoot\chariot\chariot-fast.exe` on Windows |
| `projects/pan-status/src/main.rs` | [Hermes](../objects/devices/hermes.md), [Pan](../objects/assistants/pan.md) | `cargo test --manifest-path projects/pan-status/Cargo.toml`, rebuild `%LOCALAPPDATA%\Pan\control\pan-status.exe` on Windows |
| `skills/pantheon/SKILL.md` | [Hermes](../objects/devices/hermes.md), [Helios](../objects/devices/helios.md), [Atlas](../objects/devices/atlas.md) | Copy to `~/.agents/skills/pantheon/SKILL.md` on Hermes, Helios, and Atlas |
| `bootstrap.ps1`, `devices/hermes/*`, `devices/helios/profile.json`, or `provisioning/*` | [Hermes](../objects/devices/hermes.md), [Helios](../objects/devices/helios.md), [Hermes bootstrap](../objects/infrastructure/hermes-bootstrap.md), [Hermes recovery](../processes/hermes-recovery.md), [Helios recovery](../processes/helios-recovery.md) | `bash tests/hermes.sh`, `tests/hermes.ps1`, and `tests/helios.ps1` |
| Any Markdown doc or `for-agents/` card | [Publish check](../processes/publish-check.md) | `for-agents/_tools/index.py` and `links.py` |

## Backward impact from outside consumers

Files outside this checkout point into or copy from Pantheon. Moving or renaming the repo paths below breaks live machines silently unless every outside consumer is updated too.

| External location | Coupling type | Repo source |
| --- | --- | --- |
| `~/.local/bin/pan` on Hermes WSL | Symlink | `projects/pan/bin/pan` |
| `%LOCALAPPDATA%\Pan\control\pan.ps1` on Hermes | Auto-synced copy on `pan` run | `projects/pan/windows/pan.ps1` |
| `$HOME/.local/share/pan/bin/pan-search` on Hermes | Compiled release binary registered in T3 MCP | `projects/pan/src/main.rs` |
| `%LOCALAPPDATA%\Pan\Aethalides\aethalides.py` on Hermes | Manual installed copy | `projects/pan/aethalides.py` |
| `$HOME/Pan/.opencode/plugins/pan-tools.js` on Hermes | Manual installed copy | `projects/pan/opencode/pan-tools.mjs` |
| `$HOME/Pan/{opencode.json,AGENTS.md}` on Hermes | Private prompt and schema contract kept in sync | `projects/pan/SPEC.md` |
| `$ModelRoot\bin\{control.ps1,circe.cmd,phaethon.cmd,chariot.cmd}` on Helios | Manual installed copies | `devices/helios/bin/` |
| `$ModelRoot\chariot\{run.cjs,reporter.cjs,SKILL.md,chariot-search.exe,chariot-fast.exe}` on Helios | Installed Chariot runner and compiled Rust search and hot-path binaries | `devices/helios/chariot/`, `projects/chariot-search/src/main.rs`, `projects/chariot-cli/src/main.rs` |
| `%LOCALAPPDATA%\Pan\control\pan-status.exe` on Hermes | Optional compiled Windows status helper for YASB | `projects/pan-status/src/main.rs` |
| `~/.agents/skills/pantheon/SKILL.md` on Atlas, Helios, and Hermes | Installed shared fleet routing skill | `skills/pantheon/SKILL.md` |
| `$ModelRoot\.opencode\plugins\helios-tools.js` on Helios | Manual installed copy | `devices/helios/opencode/helios-tools.mjs` |
| `~/.config/pantheon/shell.sh` on Hermes WSL | Installed copy sourced by `.bashrc` and `.profile` | `provisioning/shell.sh` |
| `%USERPROFILE%\.wslconfig`, `.config\yasb\`, `komorebi.json`, `whkdrc`, `Pictures\wallpapers\` | Installed copies from bootstrap | `devices/hermes/` |

## Inputs

- Reference (every run): `../objects/CONTEXT.md`
- Reference (every run): `../processes/CONTEXT.md`

## Check

Every card linked above resolves under `python3 -I for-agents/_tools/links.py for-agents`, and no live external consumer path in this table reveals a real username or private machine address.
