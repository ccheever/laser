const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const out = k.memory.grow(1) * 65536
for (const op of [0, 1, 2, 3]) {
    assert.equal(k.laser_ce_probe_hook_contract(op, out), 4)
}
for (const [head, count] of [[16, 0], [0, 17], [16, 1]]) {
    assert.equal(k.laser_ce_probe_hook_ring(head, count, 16, out), 4)
}
assert.equal(k.laser_ce_probe_hook_ring(1, 1, 1, out), 4)
