// OpenCode 2.5.1. Filter the model request without granting permissions.
const build = new Set(["read", "glob", "grep", "edit", "write", "apply_patch", "shell", "websearch", "webfetch"])
const search = /^t3u-[0-9a-f]{8}-pan_everything_search$/

function filter(event) {
  if (event.model.providerID !== "pan-local" || event.model.id !== "pan-qwen") return
  const tools = event.tools
  if (event.agent === "pan-files") {
    // Keep the original object so OpenCode dispatches the alias to the registered tool.
    const matches = Object.keys(tools).filter(name => name === "pan_everything_search" || search.test(name))
    event.tools = matches.length === 1 ? { pan_everything_search: tools[matches[0]] } : {}
  } else if (event.agent === "build") {
    event.tools = Object.fromEntries(Object.entries(tools).filter(([name]) => build.has(name)))
  } else {
    event.tools = {}
  }
}

export default {
  id: "pan-tools",
  async setup(ctx) {
    for (const hook of ["context", "compaction", "generate"]) {
      await ctx.session.hook(hook, async event => filter(event))
    }
  },
}
