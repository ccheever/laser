const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const out = k.memory.grow(1) * 65536
assert.equal(k.laser_ce_probe_children_contract(0, out), 0)
assert.equal(k.laser_ce_probe_children_contract(1, out), 4)
