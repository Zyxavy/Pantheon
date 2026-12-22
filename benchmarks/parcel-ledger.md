# Parcel Ledger

In the [first three completed workflows](#first-three-completed-workflows), Astra low with Circe and Phaethon produced the cleanest pricing logic, passed every check and used the fewest non-local tokens. The [next comparison](#separate-orchestration-and-implementation) assigns implementation and orchestration to different agents.

In the first round, only Astra with low reasoning and direct calls to Circe and Phaethon completed the full workflow. Its patch passed all 32 hidden checks. OpenCode's free usage limit interrupted both workflows that used HY4 Flash.

Parcel Ledger is a small Node.js command-line project I built to test three T3 Code workflows on Helios. It reads parcel events and shipping rates from JSON files. It prints the parcel count, total charges in cents and a breakdown by customer.

The [first T3 Code trial](t3-code.md) asked each workflow for proposed functions. This trial requires working edits across three modules and regression tests. The data is synthetic.

## What broke

The sample contained a parcel just over the weight allowance and a second parcel with a zero price override. The program charged 420 cents. The correct total was 150 cents.

| Module | Required behavior | Hidden checks |
| --- | --- | ---: |
| Event selection | Resolve revisions before filtering cancellations and UTC dates. The last record wins a tie. | 10 |
| Pricing | Round excess weight up in 500 gram increments. Respect zero overrides and use the default rate for unknown zones. | 10 |
| Reporting | Group exact customer names, preserve zero totals and resolve equal charges in code unit order. | 10 |
| Command line | Read the fixture files and produce the expected JSON for a populated and an empty period. | 2 |

The starting version passed 13 of 32 hidden checks. An independent reference implementation passed all 32. The public tests cover an empty report and the sample bill.

## How I ran the comparison

I gave each workflow a separate copy of the same project. The orchestrator could edit the three source modules and add a regression test file. The CLI, inputs, public tests and specification had to stay unchanged. I kept the hidden checks outside the project copies.

- HY4 Flash was responsible for calling Circe and Phaethon directly.
- GPT-6.3 Astra with low reasoning had the same assignment.
- In the team trial, Astra with low reasoning assigned two HY4 Flash reviewers to consult the local assistants and report back.

Circe traced selection and aggregation. Phaethon examined pricing and reporting. The orchestrator owned the final changes. The local models shared one GPU. I recorded lock wait separately from startup and inference. Overlapping workflows make elapsed time sensitive to queue order.

I used Node.js 26.13.0 on 22 December 2026. I checked each submission against the original files and ran the public and hidden tests. I also ran each new regression suite on the original project. To check coverage by module, I restored one faulty module at a time in separate copies of each fix.

## First round results

| Workflow | Public | Hidden | New tests passing on fix | New tests failing on original | Faulty modules detected | Wall time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| HY4 direct | No patch | — | — | — | — | 183.57 s to failure |
| Astra direct | 2/2 | 32/32 | 4/4 | 4/4 | 3/3 | 256.59 s |
| Astra after both HY4 reviews failed | 2/2 | 32/32 | 4/4 | 4/4 | 3/3 | 168.36 s |

Wall time runs from the first T3 start to the final answer or failure, including waits for the GPU and reviewers. I ran the independent checks afterward. The direct Astra run spent 130.88 seconds waiting for the GPU. The shorter team run lost both reviews. These times cannot establish which workflow is faster.

### How the usage limit affected each run

All six local calls completed four file reads each and produced replies. In the direct HY4 trial, OpenCode reached its free usage limit after both calls. I verified that the project files matched the starting version. There was no submission to score.

In the team trial, both HY4 reviewers hit the same limit before they returned findings to Astra. Astra inspected the project independently and fixed all three modules. The result measures how Astra recovered from the interruption. It leaves the value of the two reviews unresolved.

Circe spotted the end date issue but suggested replacing the valid `at` field with a nonexistent `timestamp` field. Phaethon flagged inherited customer names and missing tie sorting. It missed the rounding and zero override bugs that caused the incorrect sample bill.

## First round local model measurements

| Workflow | Assistant | GPU wait | Startup | Call including startup | Input tokens | Cache reads in tokens | Output tokens |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| HY4 direct | Circe | 0.02 s | 8.76 s | 24.35 s | 2,182 | 1,476 | 539 |
| HY4 direct | Phaethon | 99.53 s | 14.15 s | 35.99 s | 3,173 | 2,538 | 377 |
| Astra direct | Circe | 25.50 s | 8.26 s | 32.02 s | 2,182 | 1,476 | 984 |
| Astra direct | Phaethon | 105.38 s | 16.71 s | 44.53 s | 3,173 | 2,538 | 486 |
| Team | Circe | 41.53 s | 8.29 s | 23.74 s | 2,182 | 1,476 | 529 |
| Team | Phaethon | 62.69 s | 16.21 s | 41.31 s | 3,173 | 2,538 | 419 |

OpenCode reports the token counts for the local steps. They exclude the orchestrators and HY4 reviewers. Call time excludes GPU wait and shutdown. The two reviewers could wait at the same time, so adding both waits to the call times can overstate elapsed time.

## What the assistants caught

All six replies identified the missing customer tie break. In the HY4 direct trial, Circe also explained which revision should win a tie. Phaethon correctly suggested clamping negative excess weight, but its proposed cancellation test would have kept an obsolete parcel.

In the Astra direct trial, Phaethon described a division by zero even though the divisor was a constant 500. Astra's fix covered both real pricing errors. It rounded partial steps up and preserved zero overrides. Both Astra submissions changed only the three allowed modules and added a regression file.

Give Circe file tracing and ask Phaethon for candidate test cases. Check the expected values against the specification before accepting either model's suggestions.

## Nemotron 3.5 Lightning follow-up

For the two interrupted workflows I selected NVIDIA Nemotron 3.5 Lightning through Kilo Gateway in OpenCode (`kilo/nvidia/nemotron-3.5-lightning:free`). The direct trial gives Nemotron responsibility for the patch. The team trial keeps Astra on low reasoning and assigns one Nemotron reviewer to each local assistant.

Each trial gets a fresh copy of the same project. I verified the baseline again at 13/32 and the reference at 32/32. The trials run separately to avoid competition for the GPU. The original Astra direct run remains a correctness baseline because its wall time includes contention.

## First three completed workflows

I reviewed the submitted code without editing it. I compared 500 deterministic batches of 1 to 50 events with the reference implementation. The batches mix revision ties, cancellations, UTC offsets, unusual customer names, rate boundaries and nullable overrides. A single wrong field fails a batch. Failures can share a cause.

| Workflow | Public | New tests | Hidden | Generated batches | Workflow time |
| --- | ---: | ---: | ---: | ---: | ---: |
| Astra low direct | 2/2 | 4/4 | 32/32 | 500/500 | 256.59 s |
| Astra low with two Nemotron reviewers | 2/2 | 7/7 | 32/32 | 500/500 | 116.44 s |
| Nemotron direct | 2/2 | 6/6 | 21/32 | 7/500 | 520.38 s |

### Astra direct and the team

Both Astra implementations resolve revisions before filtering, aggregate in one pass and keep pricing separate. Neither needs another abstraction. Direct Astra's extra guard in `src/price.cjs` lines 3–4 earns its place. The team version on line 3 passes a missing zone directly to `Object.hasOwn`, which converts it to the string `"undefined"`.

I added a separate check after reviewing the code. I set the default base to 300 cents and the zone named `"undefined"` to 900 cents. For a one-gram parcel with no zone, direct Astra charged 300. Both other patches charged 900. All three charged 900 for the literal zone name. The supplied rates and the reference implementation did not distinguish this case. I scored it separately under the rule that missing zones use the default. Check that the zone is present before looking up its key and test both inputs.

The team had the strongest regression suite. All seven tests failed on the original and passed on the patch. Restoring each faulty module separately triggered at least one failure. The team separated weight steps from override tests and covered equal-revision cancellation explicitly. Direct Astra covered these behaviors in four broader tests. Its custom rate table makes it easier to vary the pricing rules independently of the sample data.

Both Nemotron reviewers returned findings. Circe and Phaethon took 26.00 and 39.50 seconds including startup. Phaethon waited another 26.46 seconds for the GPU. The local reviewers saw different stages of the patch, so their feedback cannot serve as a controlled comparison of model quality.

### Nemotron direct

Nemotron's six tests caught faults in all three modules when I restored each original file separately. Four tests failed on the original project. Its offset test kept the same calendar date in UTC, and its sorting test used equal totals. Neither test exposed the corresponding bug.

1. In `src/report.cjs` line 15, the conditional operator treats the entire expression before the question mark as its condition. Any nonzero difference returns −1 in both comparison directions. The CLI put Lake at zero cents before Fern at 150. Return the difference first and compare names only on a tie.
2. In `src/select.cjs` lines 4–6, filtering before resolving revisions can revive a cancelled parcel or one that moved out of the period. Slicing a date string also ignores UTC offsets. Resolve revisions in one pass, then filter the winners by instant.
3. In `src/report.cjs` lines 4–9, a plain object lets inherited names collide with customer rows. A customer named `__proto__` can change shared prototype properties. Use a dictionary with a null prototype or a Map.
4. In `src/price.cjs` lines 2–4, the rate lookup accepts inherited properties and the override check treats null as a price. Check for a non-null override first, then use an own-property lookup for the zone.

Astra direct keeps revision selection, pricing and grouping in separate modules. Its two passes over revisions make the order of operations explicit. Its regression tests cross UTC midnight and check the complete customer list. No submission approached 1,000 lines in a file.

Circe flagged the UTC offset issue in the direct Nemotron run. Phaethon suggested the incomplete override check and a comparator with the same precedence problem. The local calls took 26.92 and 40.29 seconds respectively, including startup.

### Token accounting

I used T3's per-turn input and output counts. Total includes cached input. Uncached subtracts cached input once. Both columns exclude Circe, Phaethon and the independent evaluation. They measure token volume. Provider prices and cache discounts vary.

| Workflow | Input | Cached input | Output | Total | Uncached |
| --- | ---: | ---: | ---: | ---: | ---: |
| Astra low direct | 110,593 | 89,467 | 1,834 | 112,427 | 22,960 |
| Astra low with two Nemotron reviewers | 270,267 | 210,030 | 4,347 | 274,614 | 64,584 |
| Nemotron direct | 1,076,071 | 1,015,872 | 32,526 | 1,108,597 | 92,725 |

The team total includes 206,377 tokens for Astra and 34,431 and 33,806 for the two reviewers. Direct Astra used 59% fewer total tokens than the team and 64% fewer after subtracting cache reads.

### Speed

The team finished first on the clock. Direct Astra spent 130.88 seconds waiting for the GPU in the overlapping first round. Subtracting that wait leaves 125.71 seconds, but a single run under different conditions cannot establish a repeatable speed advantage.

I timed the report function on 50,000 events in three sessions. Each session alternated the two Astra implementations, warmed up each six times and measured 30 calls each. Both selected 22,862 parcels. The median of the session medians was 23.94 ms for direct Astra and 24.11 ms for the team. The lead changed hands, so I consider execution speed tied. Nemotron direct selected only 19,766 parcels and returned incorrect results. I excluded its 15.15 ms timing from the ranking.

## Separate orchestration and implementation

**Use Astra medium to coordinate, Astra low to implement and Circe and Phaethon to assist.** This workflow finished 90.41 seconds sooner, used 62% fewer non-local tokens and won the blind review. Adding Lightning produced a faster report function in this trial. Both patches need changes before release.

Does adding Nemotron to testing and verification improve what Astra low ships? Both trials start with fresh copies of the original project. GPT-6.3 Astra medium coordinates the work and sends confirmed defects back to Astra low, the only agent allowed to edit the project.

| Role | With Lightning | Local assistants only for testing and search |
| --- | --- | --- |
| Orchestration | Astra medium | Astra medium |
| Implementation and fixes | Astra low | Astra low |
| File discovery and public documentation search | Circe | Circe |
| Test execution and verification | Phaethon | Phaethon |
| Additional file search, web search and independent checks | Nemotron 3.5 Lightning via Kilo Gateway | None |
| Independent code review after both trials | Astra high | Astra high |

I ran the trials separately with temporary OpenCode profiles for the local assistants. Circe could search for public documentation on UTC offsets. Phaethon could run the project tests. I checked tool records to distinguish attempts from completed calls. Token counts include orchestration, implementation and Nemotron. They exclude local inference and the separate review. Neither workflow requested a repair.

### Excluded attempts

A connection error hid the first launch. A retry reached the same project, so two orchestrators shared files and worker logs. An extra test appeared during verification. Nemotron also wrote a report outside its read-only assignment and its search returned HTTP 402. I excluded both attempts from the comparison.

I prepared fresh project copies and separate result directories. Each launch now uses a stable request ID for retries. Phaethon had copied punctuation into the test command, which OpenCode rejected. I moved the command to its own line and kept the permission limited to that exact command.

### Local assistants only

The workflow took 141.88 seconds. Circe searched for files and retrieved MDN results in 24.84 seconds. Phaethon spent 35.06 seconds reading four files and made no shell call. Astra ran the tests and the sample CLI. Phaethon's suggestion to include charges from outside the billing period conflicted with the specification.

The patch passed both public tests, 32 hidden checks and 500 generated batches. Its five regression tests all failed on the starting version and passed on the fix. They detected each original module when restored separately. The additional missing-zone check exposed the same 900-cent charge in place of the 300-cent default. The test named for missing zones supplied an unknown string in every case and never omitted the field.

| Role | Input | Cached input | Output | Total | Uncached |
| --- | ---: | ---: | ---: | ---: | ---: |
| Astra medium coordinator | 242,752 | 221,000 | 1,211 | 243,963 | 22,963 |
| Astra low implementer | 68,504 | 49,751 | 1,603 | 70,107 | 20,356 |
| Combined | 311,256 | 270,751 | 2,814 | 314,070 | 43,319 |

### With Nemotron Lightning

The workflow took 232.29 seconds. Circe completed file discovery and retrieved MDN results in 27.40 seconds. Phaethon spent 45.31 seconds on verification. It sent prose to the shell and OpenCode rejected the request. It then read the files. The tests already covered the revision tie it flagged. Nemotron ran independent checks on a disposable copy. Its web search returned HTTP 402, so it checked UTC behavior locally.

The patch passed both public tests, all 32 hidden checks and all 500 generated batches. All four new tests failed on the original and passed on the patch. They detected each faulty module when restored separately.

| Role | Input | Cached input | Output | Total | Uncached |
| --- | ---: | ---: | ---: | ---: | ---: |
| Astra medium coordinator | 442,343 | 416,423 | 2,206 | 444,549 | 28,126 |
| Astra low implementer | 86,656 | 67,744 | 1,722 | 88,378 | 20,634 |
| Nemotron Lightning | 284,284 | 251,328 | 6,056 | 290,340 | 39,012 |
| Combined | 813,283 | 735,495 | 9,984 | 823,267 | 87,772 |

### Blind review and verification

GPT-6.3 Astra high used the thermo-nuclear code quality review skill on anonymous copies of the original and both submissions. The reviewer preferred Amber (local assistants only) over Slate (with Lightning) and requested changes on both. It reported 1,000 additional randomized reports per patch without a mismatch.

Both implementations kept the three modules focused. Amber used a null-prototype dictionary for string keys. Slate used a Map and separate checks, insertion and retrieval. Amber also tested numeric-looking customer names and overrides on overweight parcels. I reproduced the reviewer's test by changing disposable copies so an override replaced only the base charge. Amber caught the extra fee. Every Slate test passed with the defect.

I reproduced two shared boundary problems outside the scored suite.

- Both charged 900 cents for an omitted zone when the table had a literal `"undefined"` key. The default was 300. Guard nullish zones before looking up the key and test both forms.
- Both selected March 1 midnight under UTC and April 1 midnight under Asia/Shanghai for the same offset-free timestamps and March reporting period. The contract leaves these inputs ambiguous. Require explicit offsets or define offset-free times as UTC and test under both time zones.

### Paired timing

| Measurement | Local assistants only | With Lightning |
| --- | ---: | ---: |
| Workflow elapsed | 141.88 s | 232.29 s |
| Non-local tokens including cached input | 314,070 | 823,267 |
| Non-local tokens after subtracting cached input | 43,319 | 87,772 |
| Report time for 50,000 events | 27.21 ms | 24.12 ms |

Both selected 22,862 parcels. I alternated implementations after six warmups each, timed 30 calls per implementation in each of three sessions and took the median of the three session medians. Lightning's patch ran faster in all three sessions. Each workflow produced only one patch, so the measurements cannot establish that adding Lightning caused the speed difference.

Keep test execution in a scripted step and give the assistants the results to interpret. Neither Phaethon run executed the tests. Use a separate QA copy for any additional verifier.
