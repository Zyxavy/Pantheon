# Pantheon publishing rules

Treat every file in this repository as public. These rules apply to every directory, branch, and commit. Protect Atlas, Helios, Hermes, and any other device or account connected to them.

## What belongs here

Write device guides, reusable scripts, and example configurations for readers who use their own machines. Use the public device names and general hardware descriptions already in the README. Use placeholders, environment variables, or local discovery for values that vary by machine.

- Make sure to always use `$unslop` skill when documenting.

## What stays private

Never put personal files, live device files, or material that could grant access to a device in this repository. Do not copy, generate, stage, commit, or push any of the following.

- Personal documents, private messages, prompts, conversation histories, account details, and paths that reveal usernames or private projects.
- Passwords, tokens, API keys, private keys, cookies, recovery codes, pairing codes, and links or QR codes that grant access.
- Device identifiers, serial numbers, real hostnames, network addresses, Wi-Fi names, remote access endpoints, and network maps.
- Live T3 Code, T3 Connect, OpenCode, Codex, or Antigravity settings, authentication stores, session databases, shell histories, and files from user profiles.
- Raw logs, diagnostic reports, screenshots, disk inventories, backups, model weights, and exports that contain local data.

Keep private inputs and generated output outside the checkout, even when Git ignores them. Write examples from scratch with fictitious data. Never link a repository file to a private location. Keep secrets out of command examples, commit messages, pull requests, and issue reports.

## Before staging or publishing

1. Run `git status --short --untracked-files=all`. Read each new file and review changes to tracked files. Check filenames, links, embedded data, and metadata.
2. Stage only reviewed paths by name. Never use blanket staging, force-add ignored files, or weaken ignore rules to include local data.
3. Run `git diff --cached --name-status` and `git diff --cached`. Check the entire staged set, including changes that were already staged. Verify that commit metadata uses a public or GitHub noreply address.
4. Before pushing, review every outgoing commit. A later deletion leaves the original contents in Git history.

If you cannot verify that a file is safe to publish, leave it out. If you find sensitive data in the index or history, stop the commit or push and tell the owner which path is affected. Never repeat the sensitive value. If a credential was exposed, recommend revoking or rotating it. Ask before rewriting shared history.
