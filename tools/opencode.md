# OpenCode

I run OpenCode through [T3 Code](../setup/t3-code.md) on all three machines. On Hermes, I use OpenCode 2.5.1 in WSL.

On [Helios](../devices/helios/README.md), I configured two [primary agents](https://opencode.ai/docs/agents/) with a local llama.cpp server. [Circe](../projects/circe/README.md) searches and reads files. [Phaethon](../projects/phaethon/README.md) can also propose commands and edits for approval. The [Windows launchers](../setup/helios.md) keep web search off by default. Switch agents explicitly and keep background tasks on the active model.

For [Pan](../projects/pan/README.md), I use a project-specific connection to llama.cpp. The [Pan specification](../projects/pan/SPEC.md) includes a local profile for filename searches with pan-files and project work with Build. The profile asks for approval before commands and web searches. T3 adds its own tools and permissions. The [supervised tests](../benchmarks/pan.md#supervised-t3-checks-on-ac-power) exceeded the 16K window even after I disabled six inherited MCP servers for Pan.
