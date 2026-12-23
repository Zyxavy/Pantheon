# Pantheon agent guide and publishing rules

Treat every file in this repository as public. These rules apply to every directory, branch, and commit. Protect Atlas, Helios, Hermes, and any connected device or account.

## Where to go

| Task | Start here |
| --- | --- |
| Explore devices, assistants, scripts, or change impact | [for-agents/AGENTS.md](for-agents/AGENTS.md) |
| Read the public repository overview | [README.md](README.md) |
| Review Pan setup and architecture | [projects/pan/SPEC.md](projects/pan/SPEC.md) |
| Review local model benchmarks | [benchmarks/README.md](benchmarks/README.md) and [benchmarks/pan.md](benchmarks/pan.md) |

## What belongs here

Write device guides, reusable scripts, and example configurations for readers who run their own machines. Use the public device names and general hardware descriptions already in [README.md](README.md). Use placeholders, environment variables, or local discovery for values that vary by machine.

Always apply the `$unslop` skill when writing or editing documentation.

## What stays private

Never copy, generate, stage, commit, or push personal files, live device files, or anything that grants access to a device.

- Personal documents, private messages, prompts, conversation histories, account details, and paths that reveal usernames or private projects.
- Passwords, tokens, API keys, private keys, cookies, recovery codes, pairing codes, and links or QR codes that grant access.
- Device identifiers, serial numbers, real hostnames, network addresses, Wi-Fi names, remote access endpoints, and network maps.
- Live T3 Code, T3 Connect, OpenCode, Codex, or Antigravity settings, authentication stores, session databases, shell histories, and user profile files.
- Raw logs, diagnostic reports, screenshots, disk inventories, backups, model weights, and exports that contain local data.

Keep private inputs and generated outputs outside this checkout, even when Git ignores them. Write examples from scratch with fictitious data. Never link a repository file to a private location. Keep secrets out of commands, commit messages, pull requests, and issue reports.

## Before staging or publishing

1. Run `git status --short --untracked-files=all`. Read each new file and review every change to tracked files. Check filenames, links, embedded data, and metadata.
2. Stage only reviewed paths by name. Never use blanket staging, force-add ignored files, or weaken ignore rules to include local data.
3. Run `git diff --cached --name-status` and `git diff --cached`. Review the entire staged set, including previously staged changes. Verify that commit metadata uses a public or GitHub noreply address.
4. Review every outgoing commit before pushing. A later deletion leaves the original contents in Git history.

Leave out any file you cannot verify as safe to publish. If you find sensitive data in the index or history, stop the commit or push and tell the owner which path is affected without repeating the value. Recommend revoking or rotating any exposed credential, and ask before rewriting shared history.
