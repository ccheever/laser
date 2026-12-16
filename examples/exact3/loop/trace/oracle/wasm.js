const fs = require('node:fs')
const assert = require('node:assert/strict')
const moduleBytes = fs.readFileSync(process.argv[2])
const mod = new WebAssembly.Module(moduleBytes)
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const api = new WebAssembly.Instance(mod).exports
const names = JSON.parse(fs.readFileSync(process.argv[3], 'utf8'))
for (const name of names) {
  const run = api["laser_lo_trace_run_" + name]
  const status = require("node:vm").runInNewContext("run(16)", { run }, {timeout: 2000})
  assert.equal(status, 0, 'trap ' + name)
  assert.equal(new DataView(api.memory.buffer).getUint32(16, true), 1, name)
}
console.log(names.length)
