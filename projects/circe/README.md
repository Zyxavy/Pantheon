# Circe

Circe is the read-only OpenCode assistant on [Helios](../../devices/helios/README.md). It runs Qwen3.5 4B Q4_K_M with a 16,384-token context window, Q8 key and value caches, and thinking off.

Run `circe on`, `circe status`, `circe toggle`, or `circe off` with the [Windows controller](../../setup/helios.md#running-and-stopping). Starting Circe stops Phaethon and interrupts any active reply.

## File search

The Circe profile permits `read`, `glob`, and `grep`, and denies shell commands, edits, and delegation. Use `glob` for filenames and `grep` for symbols or error text, then read the matching lines and cite the file. Switch to [Phaethon](../phaethon/README.md) when you need to investigate a failure or edit code.

Circe returned the expected content on all ten [offline tasks](../../benchmarks/README.md#helios-comparison), though it once used three tools where one grep was enough and added words to a digits-only request. Verify strict output formats before passing replies to another program.

## Web search

The [launcher](../../setup/helios.md) starts offline. The optional web profile asks before sending a query to TinyFish and passed the [web trial](../../benchmarks/README.md#web-shell-and-coding-tests). Circe retried a denied search in unattended tests, so stop unattended runs that repeat a blocked call. Keep private paths, code, and logs out of external queries.

## Next test

Measure search latency in a larger project using a warm OpenCode session. If generation dominates wait time, compare [Qwen3.5 2B](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/tree/main) on the same files, counting retries and checking each citation.
