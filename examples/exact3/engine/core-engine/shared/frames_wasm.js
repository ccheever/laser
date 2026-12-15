const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const out = k.memory.grow(1) * 65536
for (const [op, leaf, kind] of [[0, 0, 4], [0, 2, 4], [1, 0, 4], [1, 2, 4], [2, 2, 4], [2, 1, 3], [2, 1, 7]]) {
    assert.equal(k.laser_ce_probe_frames(op, leaf, kind, out), 4, String([op, leaf, kind]))
}
