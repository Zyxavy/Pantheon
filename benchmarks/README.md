# Local model benchmarks

I have no measurements from these machines yet. The memory and speed targets in the [Iris specification](../projects/iris/SPEC.md) are estimates.

For each run, record the device, power mode, model file, runtime version, graphics backend, and context size. Use the same prompts when comparing settings. Record cold startup time separately from the time a loaded model takes to make its first correct tool call.

| Measurement | How to report it |
| --- | --- |
| Startup | Record seconds until the server accepts a request. |
| Tool use | Record the median wait in seconds and the number of correct calls out of ten. |
| Generation | Record output tokens per second separately from prompt processing. |
| Memory | Compare available system memory before loading, during inference, and after shutdown. Count shared graphics memory once. |
