const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const out = k.memory.grow(1) * 65536
for (let op = 0; op < 9; op++) {
    assert.equal(k.laser_ce_probe_builder_contract(op, out), 4, String(op))
}
