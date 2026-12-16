const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const out = k.memory.grow(1) * 65536
if (process.argv[3] === 'limit') {
    assert.equal(k.laser_ce_probe_web_limit(out), 0)
    assert.equal(new DataView(k.memory.buffer).getUint32(out, true), 1)
} else {
    require('node:child_process').execFileSync(process.execPath, [
        '--wasm-max-mem-pages=4', __filename, process.argv[2], 'limit',
    ])
}
if (process.argv[3] !== 'limit') {
    for (const [op, phase, id] of [
        [0, 2, 1], [1, 5, 0], [1, 5, 1], [1, 6, 0], [1, 6, 2],
        [2, 5, 0], [2, 5, 2], [3, 9, 0], [3, 9, 2],
        [4, 5, 1], [4, 9, 0], [4, 9, 2],
    ]) {
        assert.equal(k.laser_ce_probe_web_contract(op, phase, id, out), 4, String([op, phase, id]))
    }
    assert.equal(k.laser_ce_probe_web_contract(4, 9, 1, out), 0)
    assert.equal(new DataView(k.memory.buffer).getUint32(out, true), 8)
}
