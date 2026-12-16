const fs = require("node:fs")
const assert = require("node:assert/strict")
const moduleBytes = fs.readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const base = w.memory.grow(1) * 65536
const output = new DataView(w.memory.buffer)
let passed = 0
for (const [name, run] of Object.entries(w)) {
  if (!name.startsWith("laser_test_cli_preflight_cases_")) continue
  output.setUint32(base, 0, true)
  assert.equal(run(base), 0, name)
  assert.equal(output.getUint8(base), 1, name)
  passed++
}
assert.equal(passed, Number(process.argv[3]))
console.log(passed)
