---
name: chariot
description: Use Chariot on Helios for project file and documentation research, running approved test suites, diagnosing failures or logs, and optional larger investigations through OpenCode.
---

# Chariot

Run `chariot --help` on the machine that holds the project. If the command is missing, report that limitation. Use only the roles the task needs.

| Task | Owner | How to use it |
| --- | --- | --- |
| File and documentation research | Circe | Run `chariot research "literal term"` in the relevant Git directory, `chariot find "filename"` for fast filename lookup, `chariot screen "question" [image]` for local Android or UI screenshot checks, or `chariot ocr FILE [--pages 1-5]` for local Markdown OCR on PDFs or page images. For a question without a known symbol, use `chariot research --semantic "question"` (or `--json`) in the Git project. The Rust tool returns up to eight chunk line ranges using a warm CPU embedding server (`chariot research --stop-embed` stops it manually). Verify cited lines. For public web research, use Circe's web profile when available and approved. Keep private material out of queries. |
| Automated test execution | Chariot scripts | Run `chariot list`. Inspect the relevant adapter before running `chariot run project:NAME` or a shared suite with `chariot run NAME`. Use `--no-ai` to skip diagnosis. Only run trusted suites that match the requested task. |
| Log interpretation and troubleshooting | Phaethon | Failed tests request a diagnosis automatically. Use `chariot explain ID` for an existing failure, `chariot diagnose "file.log"` for a local log, `chariot logcat [--file LOG] [--filter TAG] [--no-ai]` for filtered Android crash triage, or `chariot review [staged|working|branch]` for a fast local diff review. Check the proposed cause against the evidence. |
| Voice dictation | CPU Whisper | Use `chariot voice FILE [--accurate]` or `chariot voice --record [SEC]` for local CPU speech-to-text prompts (zero GPU VRAM). |
| Service status | Chariot scripts | Run `chariot status` (or `chariot status --compact`) to see whether Circe, Phaethon, or the CPU embedding daemon is running without waking a sleeping model. |
| Large independent investigations | OpenCode, optional | When delegation is authorized and useful, assign one bounded investigation through OpenCode. Request a short report with evidence and gaps. Share only approved material. |

If a project lacks a matching suite, check its guide and CI scripts and run the approved native test command directly. For reusable setup, run `chariot init` and `chariot new project:unit`. Replace the placeholder in `.agents/chariot/suites/unit.test.cjs` with a bounded check or an adapter for the native runner. Project suites run from the Git root. Verify with `chariot run project:unit --no-ai`. Keep machine paths, credentials and results out of the project.

Report the exit code and test counts. Include the receipt ID for Chariot runs. Distinguish adapter counts from underlying test counts. Exit 0 means pass, 1 means failure and 2 means incomplete or unavailable. Use `chariot show ID` to recover a saved result. Keep model suggestions separate. Report missing checks and stop on permission errors. Never claim an app passed because the Android readiness suite passed.
