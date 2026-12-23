# OpenCode

I run OpenCode through [T3 Code](../setup/t3-code.md) on Atlas, Helios, and Hermes.

On [Helios](../devices/helios/README.md), two [primary agents](https://opencode.ai/docs/agents/) share a local llama.cpp setup. [Circe](../projects/circe/README.md) searches and reads files, while [Phaethon](../projects/phaethon/README.md) can also propose commands and edits for approval. The [Windows launchers](../setup/helios.md) start with web search off.

On Hermes, [Pan](../projects/pan/README.md) connects to a local Windows llama.cpp server from a private `~/Pan` workspace. Its profile asks before running shell commands, edits, web searches, or page fetches. A [local plugin](../projects/pan/SPEC.md#63-limit-the-tools-in-each-request) filters tool definitions to keep requests inside Pan's 16,384-token window, as measured in the [16K benchmarks](../benchmarks/pan.md#stage-63-at-16k).
