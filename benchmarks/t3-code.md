# T3 Code orchestration on Helios

All three workflows returned the right settings and passed all 12 code checks. I would use one orchestrator for this workload. Only the HY4 direct run received faulty code to review, and HY4 fixed it.

I compared three ways to assign the same work to [Circe](../projects/circe/README.md) and [Phaethon](../projects/phaethon/README.md).

| Trial | Orchestrator | Who calls the local assistants |
| --- | --- | --- |
| HY4 | OpenCode HY4 Flash | HY4 directly |
| Astra | GPT-6.3 Astra with low reasoning | Astra directly |
| Team | GPT-6.3 Astra with low reasoning | HY4 Flash under Astra |

## Procedure

I use a disposable directory outside Pantheon. Each trial gets identical synthetic files. The orchestrator can see the workers' replies. The independent checks stay outside the workers' directories.

1. Circe searches for three production settings. The files include a staging configuration and an override. I check the effective values and the cited lines separately.
2. Phaethon reads three faulty JavaScript functions and their contracts. Four checks per function cover nullish fallback, interval boundaries and stable deduplication without input mutation.
3. The orchestrator reviews the returned evidence and submits its answer. I score the proposals before and after review to see what changed.

Each worker runs through OpenCode with web search off. The launcher starts one local model, records its reply and stops it before the next call. Worker time includes startup and the OpenCode request. It excludes shutdown and any review by the orchestrator. The models share a GPU, so I run them in sequence.

Only synthetic material belongs in this trial. The local workers run on the laptop, but the orchestrator can receive excerpts and proposed code. Keep prompts, session records and private settings outside the checkout.

## Results

The original faulty code passed 5 of 12 checks. A reference implementation passed all 12.

| Trial | Settings | Correct citations | Before review | After review | Circe time | Phaethon time | Worker total | Startup within total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| HY4 | 3/3 | 3/3 | 10/12 | 12/12 | 26.26 s | 32.58 s | 58.84 s | 31.34 s |
| Astra | 3/3 | 3/3 | 12/12 | 12/12 | 22.74 s | 30.31 s | 53.05 s | 24.97 s |
| Team | 3/3 | 3/3 | 12/12 | 12/12 | 21.68 s | 31.57 s | 53.25 s | 24.95 s |

I verified Circe's three values and line references against the synthetic files in each run. In the HY4 trial, Phaethon sorted a copy of the array before removing duplicates. That changed the order of the numbers. HY4 replaced the sort with a set and preserved the order of first appearance.

In the direct Astra trial, Phaethon's functions passed all 12 checks. Astra shortened the fallback expression without changing its behavior. In the team trial, both HY4 subagents returned results to Astra. The final version replaced repeated array searches with a set. Both versions passed all checks.

## What the comparison tells us

After subtracting startup, the local calls took 27.50 seconds for HY4, 28.08 for Astra and 28.30 for the team. The timer excluded delegation and review, so these results cannot rank the orchestrators by total time.

For a fair test of review quality, give each orchestrator the same faulty proposals. Repeat the trials and time the full request through the final verified answer. Until then, I would reserve the team workflow for jobs with independent pieces that need separate reviewers.

The [Parcel Ledger follow-up](parcel-ledger.md) tests multi-file edits, regression coverage and what happened when both HY4 reviewers reached the free usage limit.
