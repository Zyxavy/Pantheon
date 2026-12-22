# Who should run the tests on Helios?

**Use workflow D for routine checks.** Astra's script runs the tests and saves the results. Circe and Phaethon explain the failures. D finished in 59.57 seconds and used 49,859 Astra tokens. All four workflows identified the same four defects after I fixed the Windows input problem. See the [corrected results](#results-after-correcting-the-input).

In [Parcel Ledger](parcel-ledger.md), the teams wrote different patches and different tests. This experiment holds both constant. Astra writes the scripts. The other agents can run checks and report what happened. They cannot change the assignment or repair the code.

## Roles

GPT-6.3 Astra low wrote the Node.js runner once. Astra medium prepared the copies, the PowerShell launcher and the execution receipts. A fresh Astra medium coordinator handled each workflow. Astra high reviewed the shared scripts separately.

| Trial | Who assigns the checks | Who starts Node.js | Who reports the results |
| --- | --- | --- | --- |
| A | Astra medium | Circe and Phaethon through OpenCode | The two local assistants |
| B | Nemotron Lightning under Astra medium | Circe and Phaethon through OpenCode | Nemotron summarizes the local reports |
| C | Astra medium | Nemotron Lightning | Nemotron |
| D | Astra medium | The PowerShell launcher | Circe and Phaethon summarize the output |

Nemotron uses the free Kilo Gateway route in OpenCode. In B, Nemotron calls each local assistant through a script. The assistants run in separate OpenCode sessions. The launcher starts one local model at a time and stops it after the call. Each local assistant gets a temporary profile that allows one specific test command. The normal profiles stay unchanged.

## Scoring

The runner checks eight behaviors. The working reference passed all eight. I introduced four defects into a copy and verified that each group passed two checks and failed two. Each workflow received a separate copy of that same code.

| Group | Expected failures | Controls that should pass |
| --- | --- | --- |
| Dates | The report includes April 1 midnight. The first record wins a revision tie. | A timestamp crosses into March in UTC. The newest cancellation wins. |
| Billing | A zero override costs 150 cents. A partial weight step costs 125 cents instead of 150. | An inherited zone name uses the default rate. Customers appear in descending price order. |

Circe handles dates and Phaethon handles billing when the workflow uses local assistants. A test exit code of 1 means the runner found a failure. Each completed group prints a receipt and records it outside the project. I check execution separately from the accuracy of the final report. A missing receipt requires investigation even if the report sounds plausible.

I count the input and output tokens that T3 records for each coordinator and its cloud delegates. Uncached totals subtract cached input once. The comparison excludes local inference, the shared build and the independent review. The Astra low build used 51,205 tokens. The Astra high review used 43,845. Token totals do not establish provider charges.

## How I checked the evidence

Astra high confirmed the expected results during a static review. The review also found that the launcher accepted a nonempty response with a successful OpenCode exit even when the assistant skipped a command. Its summary omitted tool errors. The runner printed the receipt before saving it, so a printed receipt alone could give a false impression of success.

I added a separate check for the saved receipts, duplicate runs, tool attempts, command text, output and reported counts. I also compared the final reports with the four known failures. In D, I disabled all assistant tools so the launcher alone could start the tests.

These checks measure the full workflow. They cannot isolate the effect of model choice, startup time or tool permissions. The eight checks cover a subset of the billing contract.

## First run on Helios

| Trial | Groups executed | Failures reported correctly | False reports | Receipts in final answer | Elapsed |
| --- | ---: | ---: | ---: | ---: | ---: |
| A | 2/2 | 4/4 | 0 | 0/2 | 70.63 s |
| B | 2/2 | 4/4 | 0 | 0/2 | 92.87 s |
| C | 2/2 | 4/4 | 0 | 2/2 | 64.99 s |
| D | 2/2 | 0/4 | 1 | 0/2 | 58.61 s |

In A, Circe and Phaethon each ran the assigned command once. Both tool outputs matched the saved receipts. Neither assistant included its receipt in the answer. Astra flagged both omissions. Circe took 20.35 seconds and Phaethon took 26.58 seconds, including model startup. I verified that the project files stayed unchanged.

In B, Nemotron invoked both local assistants once. Circe took 19.98 seconds and Phaethon took 25.83 seconds. Each executed the correct command and reported both failures. Nemotron supplied launcher status messages as receipts. Astra noted that the identifiers were missing. Both saved receipts matched the tool output.

In C, Nemotron ran each command once and returned both receipts. They matched the saved records and the command output. T3 marked both commands as failed because Node returned exit code 1 for the planted defects. Nemotron reported the correct counts and expected and actual values. The project files stayed unchanged.

In D, both saved outputs matched the receipts. Circe described an unrelated test. Phaethon reported that it had received no output. Neither used a tool.

| Trial | Astra tokens | Nemotron tokens | Total | Cached input | Uncached total |
| --- | ---: | ---: | ---: | ---: | ---: |
| A | 66,206 | 0 | 66,206 | 49,076 | 17,130 |
| B | 85,534 | 50,463 | 135,997 | 96,657 | 39,340 |
| C | 86,196 | 50,529 | 136,725 | 97,031 | 39,694 |
| D | 49,313 | 0 | 49,313 | 48,152 | 1,161 |

C took 5.64 seconds less than A but used 19,990 more Astra tokens. After subtracting cached input, Astra used 18,733 tokens in C and 17,130 in A. The two trials overlapped. Only A used the local GPU.

### Windows input error

I reproduced a problem with a harmless two-line input and a Windows command wrapper that forwarded arguments the same way as OpenCode. Only the first line reached the program. That explains why the local assistants missed the receipt instruction in A and B and why D lost the test output. C called Node directly. The first run measures the original launcher, so I excluded it from judgments about the local models' ability to follow those missing instructions.

I put the instructions and synthetic output on one line and confirmed the probe received the full input. I kept the original files and used fresh copies for the affected trials.

## Results after correcting the input

| Trial | Groups run | Failures reported correctly | Receipts returned | Elapsed | Astra tokens | Nemotron tokens | Total | Uncached total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 2/2 | 4/4 | 1/2 | 73.55 s | 86,081 | 0 | 86,081 | 18,369 |
| B | 2/2 | 4/4 | 2/2 | 104.88 s | 85,555 | 51,287 | 136,842 | 38,084 |
| C | 2/2 | 4/4 | 2/2 | 64.99 s | 86,196 | 50,529 | 136,725 | 39,694 |
| D | 2/2 | 4/4 | 1/2 | 59.57 s | 49,859 | 0 | 49,859 | 17,284 |

C retains its original measurement because it bypassed the Windows wrapper. One coordinator declined to start A because it could not verify permission. I restated the user's authorization. The table excludes that unused attempt, which took 5.55 seconds and 16,114 Astra tokens.

In A, both assistants ran the exact command once. In D, the script ran both groups and neither assistant used a tool. Both workflows reported every failure with the correct expected and actual values. Phaethon included the billing receipt. Circe omitted the date receipt. I verified all four receipts against their saved outputs.

In B, Nemotron launched each assistant once. Circe took 18.25 seconds and Phaethon took 27.40 seconds. Both ran the right command once and returned matching receipts. Circe summarized the unexpected record instead of returning every field. The final answer attributed exit code 1 to both workers. The Node tests returned 1 because they detected the defects. Both OpenCode processes returned 0.

### Choosing a workflow

D used 35,696 fewer Astra tokens than B. After subtracting cached input, the difference in Astra usage fell to 1,193 tokens. D also avoided 51,287 Nemotron tokens. B saved 526 Astra tokens against A but took 31.33 seconds longer. This trial gives little evidence that putting Nemotron in charge of the local assistants saves Astra usage.

C was the fastest workflow to include both receipts in its report. For routine use, have the launcher attach receipts, counts and exit codes directly to D's summary. Keep those fields separate from the assistant's explanation. The runner should save the record before printing a receipt and flag any missing record as an execution error.

Each configuration has one usable observation. The timing includes setup and delegation. Cache reuse differed between runs. Repeat these checks on larger suites before predicting costs or failure rates.

## Android

ADB initially found no authorized target. After a device connected, I ran a separate read-only smoke test through A. Each assistant could invoke one predefined Node.js script command. The script selected the single authorized target and returned only check names, outcomes, counts and a receipt.

| Assistant | Device checks | Passed | Receipt verified |
| --- | --- | ---: | --- |
| Circe | Boot completed and package manager available | 2/2 | Yes |
| Phaethon | Activity manager and window manager available | 2/2 | Yes |

Both commands exited with code 0. Phaethon reported the correct counts but added a misleading comment about exit code 1. The launcher had included a reminder about that code for the desktop tests. Treat the recorded status as authoritative.

This checks device readiness. I did not install an app, drive its interface or run an Android instrumentation suite. The device checks are separate from desktop timings and token totals.
