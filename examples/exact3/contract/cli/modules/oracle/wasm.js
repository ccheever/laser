const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const ptr = api.memory.grow(1) * 65536
const names = Object.keys(api).filter(name => name.startsWith("laser_test_cli_"))
assert.equal(names.length, Number(process.argv[3]))
// A seeded loop guard can make one test nonterminating. Interrupt only
// the mutated suite and identify the specific call that failed to return.
const vm = require("node:vm")
const context = process.env.CLI_MUTATION_LOG && vm.createContext({api, ptr})
const invoke = new vm.Script("api[name](ptr)")
for (const name of names) {
  new DataView(api.memory.buffer).setUint32(ptr, 0, true)
  try {
    if (context) context.name = name
    const status = context ? invoke.runInContext(context, {timeout: 10000}) : api[name](ptr)
    assert.equal(status, 0, name)
    assert.equal(new DataView(api.memory.buffer).getUint32(ptr, true), 1, name)
  } catch (error) {
    console.error("FAIL", name.slice("laser_".length))
    throw error
  }
}
console.log(names.length, "wasm replays passed")
