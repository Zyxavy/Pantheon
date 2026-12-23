// OpenCode 2.5.1. Filter tool schemas for Helios local models without granting permissions.
const models = new Set(["circe", "phaethon"])
const circe = new Set(["read", "glob", "grep", "websearch", "webfetch"])
const phaethon = new Set(["read", "glob", "grep", "edit", "write", "apply_patch", "shell", "websearch", "webfetch"])

function keep(tools, allowed) {
  return Object.fromEntries(Object.entries(tools).filter(([name]) => allowed.has(name)))
}

function filter(event) {
  if (event.model.providerID !== "helios" || !models.has(event.model.id)) return
  if (event.agent === "circe") {
    event.tools = keep(event.tools, circe)
  } else if (event.agent === "phaethon" || event.agent === "build") {
    event.tools = keep(event.tools, phaethon)
  } else {
    event.tools = {}
  }
}

export default {
  id: "helios-tools",
  async setup(ctx) {
    for (const hook of ["context", "compaction", "generate"]) {
      await ctx.session.hook(hook, async event => filter(event))
    }
  },
}
