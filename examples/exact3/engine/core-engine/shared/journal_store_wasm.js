const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const out = k.memory.grow(1) * 65536
for (const op of [0, 1, 2]) {
    assert.equal(k.laser_ce_probe_turn_contract(op, out), 4)
}
