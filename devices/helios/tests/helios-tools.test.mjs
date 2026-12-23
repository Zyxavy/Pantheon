import assert from "node:assert/strict"
import test from "node:test"
import plugin from "../opencode/helios-tools.mjs"

const hooks = new Map()
await plugin.setup({ session: { hook: (name, fn) => hooks.set(name, fn) } })
const circeModel = { providerID: "helios", id: "circe" }
const phaethonModel = { providerID: "helios", id: "phaethon" }
const tools = {
  read: {},
  glob: {},
  grep: {},
  edit: {},
  write: {},
  apply_patch: {},
  shell: {},
  websearch: {},
  webfetch: {},
  t3_thread_launch: {},
  t3u_1234abcd_other: {},
}

for (const [name, run] of hooks) {
  test(name + " restricts Circe to read-only and web tools and leaves instructions intact", async () => {
    const event = { model: circeModel, agent: "circe", tools, system: ["instructions"], messages: [] }
    await run(event)
    assert.deepEqual(Object.keys(event.tools), ["read", "glob", "grep", "websearch", "webfetch"])
    assert.equal(event.tools.read, tools.read)
    assert.deepEqual(event.system, ["instructions"])
    assert.equal(Object.keys(tools).length, 11)
  })
}

test("Phaethon and Build keep native coding and web tools and drop T3 and MCP tools", async () => {
  for (const agent of ["phaethon", "build"]) {
    const event = { model: phaethonModel, agent, tools }
    await hooks.get("context")(event)
    assert.deepEqual(Object.keys(event.tools), [
      "read",
      "glob",
      "grep",
      "edit",
      "write",
      "apply_patch",
      "shell",
      "websearch",
      "webfetch",
    ])
  }
})

test("helper and unknown agents on Helios models receive zero tools", async () => {
  for (const agent of ["title", "compaction", "unknown"]) {
    const event = { model: circeModel, agent, tools }
    await hooks.get("generate")(event)
    assert.deepEqual(Object.keys(event.tools), [])
  }
})

test("other providers and models keep their tool lists", async () => {
  for (const other of [
    { providerID: "helios", id: "other" },
    { providerID: "other", id: "circe" },
  ]) {
    const event = { model: other, agent: "circe", tools }
    await hooks.get("context")(event)
    assert.equal(event.tools, tools)
  }
})
