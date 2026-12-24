// OpenCode 2.5.1. Filter tool schemas for Atlas local models without granting permissions.
const models = new Set(["maia", "hyas"])
const maia = new Set(["read", "glob", "grep", "websearch", "webfetch"])
const hyas = new Set(["read", "glob", "grep", "edit", "write", "apply_patch", "shell", "websearch", "webfetch"])

function keep(tools, allowed) {
  return Object.fromEntries(Object.entries(tools).filter(([name]) => allowed.has(name)))
}

function filter(event) {
  if (event.model.providerID !== "atlas" || !models.has(event.model.id)) return
  if (event.agent === "maia") {
    event.tools = keep(event.tools, maia)
  } else if (event.agent === "hyas" || event.agent === "build") {
    event.tools = keep(event.tools, hyas)
  } else {
    event.tools = {}
  }
}

export default {
  id: "atlas-tools",
  async setup(ctx) {
    for (const hook of ["context", "compaction", "generate"]) {
      await ctx.session.hook(hook, async event => filter(event))
    }
  },
}
