# Economy mode on Helios

**Keep [Workflow D](test-runners.md) for routine verification.** Economy used 35.7% fewer Astra tokens than direct coordination, but the difference fell to 1.1% after subtracting cached input. Both workflows missed the returns tests. Let the script run every group and check coverage before asking a model to explain failures.

Does delegating a complete investigation to Nemotron Lightning reduce Astra token use? The [first runner comparison](test-runners.md) covered eight checks and two local calls. This trial gives the assistants four warehouse policies to find and four test groups to run.

## Project and controls

Parcel Desk is a synthetic Node.js command line application with 12 source modules. It reads an order, reserves stock, applies discounts, calculates freight and processes refunds. The four policy documents name fictional owners. I kept the project copies, test output and model sessions outside Pantheon.

On 22 December 2026 I ran all 55 checks against the clean modules on Helios. Every check passed. I compared the two source trees and confirmed four changed lines. Those changes caused 11 failures. The sample order's net charge fell from 6,250 cents to 6,125 cents because the faulty version dropped a freight increment.

| Group | Checks | Failures | Defect |
| --- | ---: | ---: | --- |
| Inventory | 13 | 3 | Available stock includes units on hold. |
| Pricing | 14 | 2 | An order for ten units receives a 10% discount instead of 15%. |
| Shipment | 15 | 4 | Freight rounds partial 500 gram increments down. |
| Returns | 13 | 2 | The warehouse rejects an eligible return on day 30. |

The shared Astra low build took 93.70 seconds and used 151,341 tokens, including 141,652 cached input tokens. I exclude it from both coordination totals.

## What changes between trials

| Task | Direct | Economy |
| --- | --- | --- |
| Assign the investigation | GPT-6.3 Astra medium | GPT-6.3 Astra medium |
| Direct the local assistants | Astra medium | Nemotron 3.5 Lightning through Kilo Gateway in OpenCode |
| Look up contracts | Circe | Circe |
| Run the approved test commands | Phaethon | Phaethon |
| Consolidate the local reports | Astra medium | Nemotron sends one report to Astra medium |

Astra low builds the project and runner once. Each trial gets a separate copy. A PowerShell script starts Circe once for four file searches and then stops it. It starts Phaethon once for four test groups. Each request has a fresh OpenCode session. Circe can find and read files. Phaethon can run only the command for its assigned group.

The comparison isolates coordination. It uses the same local workers in both trials. Workflow D in the earlier benchmark gave the local assistants output that a script had already collected.

## How to score a run

1. Compare each reported owner and policy code with the original contract.
2. Inspect the tool records for the exact command, number of executions, exit code and output. A failed assertion is a test result. A denied command leaves a gap in coverage.
3. Check the reported totals, failing test identifiers and expected and actual values against a separate run. Count unsupported claims separately.
4. Compare the project files with the starting copy to catch edits.
5. Count Astra input and output tokens across all coordinator turns. Subtract cached input once for the uncached figure. Count Nemotron separately. Exclude local inference and the shared build. Measure elapsed time between the first coordinator start and the final reply.

## Economy results

The workflow took 212.40 seconds. Circe found all four contracts and returned all four owner and policy pairs correctly in 48.04 seconds. Phaethon took 61.79 seconds. Both times include model startup. The project files stayed unchanged.

Phaethon ran inventory, pricing and shipment once each. The report accounted for 42 of 55 checks. All 33 passes and nine failures matched the independent run. The report gave the right expected and actual values for all nine failures.

For returns, Phaethon omitted the group name and then tried to print the script. OpenCode denied both commands. Nemotron flagged the missing results. I ran the approved command separately and confirmed that 11 checks passed and two failed. The warehouse rejected a return on day 30 and left the net charge at 800 cents instead of 700. I excluded this recovery from the score.

Nemotron labeled its diagnoses as guesses. It identified the held stock and discount thresholds, but attributed two freight failures to a remote surcharge. Neither test requested remote delivery. The incorrect discount threshold also explained the pricing total that Nemotron attributed to rounding. The returns policy summary omitted that only opened goods incur a fee.

| Model | Input | Cached input | Output | Total | Uncached |
| --- | ---: | ---: | ---: | ---: | ---: |
| Astra medium | 150,226 | 129,011 | 1,287 | 151,513 | 22,502 |
| Nemotron Lightning | 69,277 | 50,688 | 3,095 | 72,372 | 21,684 |
| Combined | 219,503 | 179,699 | 4,382 | 223,885 | 44,186 |

## Direct results

The direct coordinator took 453.58 seconds through its final update. Circe found all four owners and policy codes in 43.60 seconds. Phaethon took 386.68 seconds. Model startup accounts for 11.45 and 18.30 seconds of those times. Neither trial changed any project files.

The direct report matched the same nine failing identifiers and all expected and actual values. It correctly identified the likely causes in all three tested groups. It also specified that the fee applied only to opened returns.

The first report arrived after 440.28 seconds. The verification job had exceeded its 360 second allowance and was still running. The coordinator issued a second report after the batch finished. The PowerShell process returned 0 even though OpenCode denied all 200 shell calls for returns. Phaethon tried `node check.cjs` 199 times without the group name and tried to print the file once. It never issued `node check.cjs returns`. I ran that command separately against the direct copy and reproduced the same two failures.

| Stage | Input | Cached input | Output | Total | Uncached |
| --- | ---: | ---: | ---: | ---: | ---: |
| First report | 192,119 | 171,995 | 1,086 | 193,205 | 21,210 |
| Late update | 42,310 | 41,004 | 232 | 42,542 | 1,538 |
| Combined | 234,429 | 212,999 | 1,318 | 235,747 | 22,748 |

An earlier coordinator declined the PowerShell policy override before running either job. I removed the override and used the existing Windows policy. The unused attempt took 5.20 seconds and consumed 16,152 Astra tokens. I excluded it from the comparison.

## What the extra coordinator saved

| Measure | Direct | Economy |
| --- | ---: | ---: |
| Elapsed seconds | 453.58 | 212.40 |
| Owner and policy pairs | 4/4 | 4/4 |
| Checks with verified results | 42/55 | 42/55 |
| Known failures reported accurately | 9/11 | 9/11 |
| Invented failing checks | 0 | 0 |
| Denied shell calls | 200 | 2 |
| Astra tokens including cached input | 235,747 | 151,513 |
| Astra tokens excluding cached input | 22,748 | 22,502 |
| All cloud tokens excluding cached input | 22,748 | 44,186 |

Economy saved 84,234 Astra tokens overall. Cached input accounted for 83,988 of those tokens. Before the late update, direct coordination used 1,292 fewer uncached Astra tokens. Adding Nemotron brought Economy's uncached cloud volume to nearly twice the direct total. These counts do not measure subscription usage or money saved.

I ran each workflow once. Phaethon's repeated denied calls dominated the time difference. Both coordinators used the same local script and neither controlled its retry loop. The timing alone cannot establish a speed advantage for Nemotron.

For the next trial, run all four commands from a fixed list. Save the exit code and counts for each group. Mark missing groups as incomplete and stop repeated permission failures. Give both coordinators identical saved results, then compare how accurately they explain the four defects. This experiment covered local file search and desktop verification. It did not test web search or Android devices.
