import assert from "node:assert/strict"
import test from "node:test"
import plugin from "../opencode/pan-tools.mjs"

const hooks = new Map()
await plugin.setup({ session: { hook: (name, fn) => hooks.set(name, fn) } })
const model = { providerID: "pan-local", id: "pan-qwen" }
const alias = "pan_everything_search"
const registered = "t3u-1234abcd-pan_everything_search"
const tools = { [registered]: {}, shell: {}, read: {}, websearch: {}, execute: {}, t3_thread_launch: {} }

for (const [name, run] of hooks) {
  test(name + " keeps the registered search object and leaves instructions intact", async () => {
    const event = { model, agent: "pan-files", tools, system: ["instructions"], messages: [] }
    await run(event)
    assert.deepEqual(Object.keys(event.tools), [alias])
    assert.equal(event.tools[alias], tools[registered])
    assert.deepEqual(event.system, ["instructions"])
    assert.equal(Object.keys(tools).length, 6)
  })
}

test("direct registration works and ambiguous or unrelated names fail closed", async () => {
  for (const [input, expected] of [
    [{ [alias]: {} }, [alias]],
    [{ ...tools, [alias]: {} }, []],
    [{ unrelated_pan_everything_search: {} }, []],
  ]) {
    const event = { model, agent: "pan-files", tools: input }
    await hooks.get("context")(event)
    assert.deepEqual(Object.keys(event.tools), expected)
  }
})

test("Build keeps native tools and other agents get no tools", async () => {
  for (const agent of ["build", "compaction", "unknown"]) {
    const event = { model, agent, tools }
    await hooks.get("context")(event)
    assert.deepEqual(Object.keys(event.tools), agent === "build" ? ["shell", "read", "websearch"] : [])
  }
})

test("other providers and models keep their tool lists", async () => {
  for (const other of [{ ...model, id: "other" }, { ...model, providerID: "other" }]) {
    const event = { model: other, agent: "pan-files", tools }
    await hooks.get("context")(event)
    assert.equal(event.tools, tools)
  }
})
