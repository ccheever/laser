const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const out = k.memory.grow(1) * 65536
for (const [op, value] of [[0, 0], [0, 2], [1, 0], [1, 2], [2, 0], [3, 0], [4, 0]]) {
    assert.equal(k.laser_ce_probe_shell_contract(op, value, out), 4, String([op, value]))
}
