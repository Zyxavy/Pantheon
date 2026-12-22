# Circe

Circe is the read-only OpenCode assistant on [Helios](../../devices/helios/README.md). It uses Qwen3.5 4B Q4_K_M with a 16,384 token context window, a Q8 cache and thinking off.

Use `circe on`, `circe status`, `circe toggle` and `circe off` with the [Windows controller](../../setup/helios.md#running-and-stopping). Starting Circe stops Phaethon and interrupts any active reply.

## File search

Use a glob for a filename and grep for a symbol or error message. Read the relevant lines and cite the file. When nothing matches, report the scope of the search. The profile allows read, glob and grep. It denies shell commands, edits and delegation. Switch to [Phaethon](../phaethon/README.md) to investigate a failure or change a file.

Circe returned the expected content on all ten [offline tasks](../../benchmarks/README.md#helios-comparison). It used three tools for one lookup that a single grep could answer. It also added words to a request for digits alone. Check strict output formats before passing an answer to another program.

## Web search

The [launcher](../../setup/helios.md) starts offline. The optional web profile asks before sending a query to TinyFish. Circe found the correct release date in the [web trial](../../benchmarks/README.md#web-shell-and-coding-tests). It retried a denied search, so stop unattended runs that repeat a blocked call. Keep private paths, code and logs out of external queries.

## Next test

Measure search time in a larger project with an existing OpenCode session. If generation takes most of the time, compare [Qwen3.5 2B](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/tree/main) on the same files. Include retries and verify each cited location.
