---
name: chariot
description: Use Chariot on Helios for project file and documentation research, running approved test suites, diagnosing failures or logs, and optional larger investigations through OpenCode.
---

# Chariot

Run `chariot --help` on the machine that holds the project. If the command is missing, report that limitation. Use only the roles the task needs.

| Task | Owner | How to use it |
| --- | --- | --- |
| File and documentation research | Circe | Run `chariot research "literal term"` in the relevant Git directory, `chariot find "filename"` for fast filename lookup, or `chariot screen "question" [image]` for local Android or UI screenshot checks. For a question without a known symbol, use `chariot research --semantic "question"` in the Git project. The Rust tool returns up to eight file and line hints. The first search builds a private CPU index and can take several minutes. Verify cited lines. For public web research, use Circe's web profile when available and approved. Keep private material out of queries. |
| Automated test execution | Chariot scripts | Run `chariot list`, then `chariot run NAME` for the selected suite. Use `--no-ai` to skip diagnosis. Only run trusted suites that match the requested task. |
| Log interpretation and troubleshooting | Phaethon | Failed tests request a diagnosis automatically. Use `chariot explain ID` for an existing failure or `chariot diagnose "file.log"` for a local log. Check the proposed cause against the evidence. |
| Large independent investigations | OpenCode, optional | When delegation is authorized and useful, assign one bounded investigation through OpenCode. Request a short report with evidence and gaps. Share only approved material. |

Report the receipt, counts and exit code from the script. Exit 0 means pass, 1 means failure and 2 means incomplete or unavailable. Use `chariot show ID` to recover a saved result. Keep model suggestions separate. Report missing checks and stop on permission errors. Never claim an app passed because the Android readiness suite passed.
