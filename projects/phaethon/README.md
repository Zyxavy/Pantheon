# Phaethon

Phaethon runs Qwen3.5 9B Q4_K_M on [Helios](../../devices/helios/README.md) with a 16,384-token context window, Q8 key and value caches, and thinking off. Halving context to 8,192 tokens gained only one token per second in the [Helios benchmarks](../../benchmarks/README.md#helios-comparison).

Run `phaethon on`, `phaethon status`, `phaethon toggle`, or `phaethon off` with the [Windows controller](../../setup/helios.md#running-and-stopping). Starting Phaethon stops Circe and interrupts any active reply.

## Debugging workflow

1. Supply the intended behavior or a failing test. In the first trial, Phaethon wrote a regression test that accepted the bug until I stated the expected output explicitly.
2. Locate code with the same search tools as [Circe](../circe/README.md). The profile asks before running shell commands or edits, so inspect each proposed command before approving it.
3. Confirm the test fails before the fix and passes afterward, and check the diff for unrelated edits. Phaethon passed all 13 [coding checks](../../benchmarks/README.md#web-shell-and-coding-tests) after receiving failure details, up from 4 on its first edits.
4. For larger fixes, record reproduction steps and hand selected context to Codex, Antigravity, or another OpenCode session.

## Model choice

Phaethon stays on Qwen3.5 9B Q4_K_M for weight precision. In the [three-model comparison](../../benchmarks/phaethon.md), Qwen Q3 generated 40 tokens per second against 22 for Q4 and matched Q4 on repairs, while [OxCoder-9B](https://huggingface.co/OrionLLM/OxCoder-9B) solved 3 of 5 first attempts but left both broken repairs unchanged. I removed both alternative weights and also dropped the [Qwen3.6 35B A3B trial](../../benchmarks/qwen36.md) because available RAM fell to 181 MiB.
