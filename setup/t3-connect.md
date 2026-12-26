# T3 Connect

T3 Connect links [Atlas](../devices/atlas/README.md), [Helios](../devices/helios/README.md), and [Hermes](../devices/hermes/README.md) inside [T3 Code](t3-code.md) without exposing local llama.cpp servers on the LAN. Each machine keeps its own checkouts, credentials, model weights, and receipts.

## Topology (Helios as the hub)

Keep **Helios** as the hub in a star topology so Hermes's 500 GB SSD stays lean:

- **Hermes <-> Helios:** Primary offload link. Hermes delegates heavy builds, Android/Flutter tasks, `chariot run`, `chariot screen`, `chariot ocr`, and `chariot research --semantic` to Helios so heavy SDKs, extra GGUFs, and search indexes stay on Helios's `D:` drive.
- **Atlas <-> Helios:** Desktop offload link. Atlas runs its compact CPU specialists (`maia`, `hyas`, `calypso`, `aegle`) locally and delegates CUDA inference, Android builds, and 9B Chariot tasks to Helios.
- **Atlas <-> Hermes (optional):** Skip unless you need direct thread handoffs or `pan-files` lookups while Helios is off.

## Pairing and status

1. Sign in to T3 Code on each machine and open the environment links panel.
2. Pair two machines through T3 Connect using the one-time pairing flow (start with `approval-required` access). Never paste pairing codes, device identifiers, tokens, or network addresses into chat threads or this repository.
3. From an agent thread, check linked machines with `t3_environment_links`. Confirm the target machine appears as `reachable` before delegating work.
4. If a machine is missing or its link expired, call `t3_environment_link` with a short hint (for example, `Helios` or `Hermes`) and finish pairing in the card.

## Routing work across devices

See [skills/pantheon/SKILL.md](../skills/pantheon/SKILL.md) for the shared routing rules.

| Workload | Preferred host | Why |
| --- | --- | --- |
| Heavy CUDA inference (`chariot screen`, `chariot review`, `chariot diagnose`, Phaethon 9B) | Helios | RTX 4050 6 GB VRAM and installed Chariot suite |
| Android builds, ADB checks, and `chariot logcat` | Helios | Dedicated Android/Flutter SDKs on `D:` and USB device checks |
| Linux/Debian checks, fast local filename search (`pan-files` + Aethalides NPU), and portable editing | Hermes | Debian WSL 2, 32 GB shared RAM, Arc 130V, and Intel AI Boost NPU |
| Sub-second CPU RAG/OCR (`atlas` MCP) and desktop cloud coordination | Atlas | Compact CPU specialists on `D:\Models` linked to Helios for heavy work |

- **Delegate a bounded task to another machine:** pass the target `environmentId` to `delegate_task` so weights, build caches, and logs stay on the host that runs them, returning only a concise summary.
- **Move an active thread to another machine:** use `t3_thread_handoff` instead of starting a delegate when you want to continue the conversation itself on the target host.
- **Verify where a command runs:** check `t3_environment_links` and the thread's environment indicator before running builds, tests, or Git commands.

## Working offline and reconnecting after sleep or restart

- Linking never blocks local work. When Helios or Atlas is powered off, Hermes continues running Debian WSL, Pan, `pan-search`, Aethalides, and cloud providers normally.
- If `t3_environment_links` reports `unreachable`, wake the target machine and confirm T3 Code is running there; the link reconnects automatically.
- If a link expires (`expiresAt` passed), re-pair it with `t3_environment_link` rather than reusing old codes.
- After a reboot on Atlas, Helios, or Hermes, local model servers stay off until started (`circe on`, `phaethon on`, `pan on`, `maia on`, or on-demand via `chariot` / `atlas` MCP), so reconnecting T3 Connect uses no GPU or model memory on its own.
