const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const out = k.memory.grow(1) * 65536
for (let op = 0; op < 8; op++) {
    for (const id of op === 6 ? [2] : op === 7 ? [0] : [0, 2]) {
        assert.equal(k.laser_ce_probe_view_contract(op, id, out), 4, String([op, id]))
    }
}
