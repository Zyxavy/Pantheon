# OpenCode

I run OpenCode through [T3 Code](../setup/t3-code.md) on all three machines. On Hermes, I use OpenCode 2.5.1 in WSL.

On [Helios](../devices/helios/README.md), I configured two [primary agents](https://opencode.ai/docs/agents/) with a local llama.cpp server. [Circe](../projects/circe/README.md) searches and reads files. [Phaethon](../projects/phaethon/README.md) can also propose commands and edits for approval. The [Windows launchers](../setup/helios.md) keep web search off by default. Switch agents explicitly and keep background tasks on the active model.

For [Pan](../projects/pan/README.md), I plan to give OpenCode a project-specific connection to llama.cpp. The [Pan specification](../projects/pan/SPEC.md) includes a sample configuration that keeps inference local and leaves web search off by default.
