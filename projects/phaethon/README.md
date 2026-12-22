# Phaethon

Phaethon runs Qwen3.5 9B Q4_K_M on [Helios](../../devices/helios/README.md). I kept the 16,384 token context window and Q8 cache. The [benchmarks](../../benchmarks/README.md#helios-comparison) showed little speed gain at 8,192 tokens. Thinking stays off for now.

Use `phaethon on`, `phaethon status`, `phaethon toggle` and `phaethon off` with the [Windows controller](../../setup/helios.md#running-and-stopping). Starting Phaethon stops Circe and interrupts any active reply.

## Debugging workflow

1. Give Phaethon the intended behavior or a failing test. In the first trial it wrote a regression test that accepted the bug. A general reminder did not fix that. An explicit description of the expected behavior did.
2. Locate the code with the same search tools as [Circe](../circe/README.md). Check the proposed command before approving it. The profile asks before shell commands and edits.
3. Confirm that the test fails before the change and passes afterward. Check the diff for unrelated changes. Phaethon passed all 13 [coding checks](../../benchmarks/README.md#web-shell-and-coding-tests) after I gave it the failures. Its first edits passed four.
4. For larger fixes, record the reproduction steps and remaining questions. Choose what to share with Codex, Gemini or another OpenCode session.

## Model choice

I kept Qwen Q4 as the configured default. In the [three-model comparison](../../benchmarks/phaethon.md), Qwen Q3 generated 40 tokens per second against 22 for Q4. Both passed all 13 repair checks. Q4 keeps more weight precision. I prefer it for everyday use. The small trial established a speed advantage for Q3 but did not settle which model makes fewer mistakes.

[OxCoder-9B](https://huggingface.co/OrionLLM/OxCoder-9B) solved three of five tasks on its first attempt. It missed both remaining bugs on review. The authors report training on GLM-5.3 and Fable-5.1 coding sessions, but their SWE-bench setup used OpenHands and a 256K context window. Helios used OpenCode and 16K. I deleted the OxCoder weights and kept the results. For difficult cases I also tested [Qwen3.6 35B A3B](../../benchmarks/qwen36.md).
