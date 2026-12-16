const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const out = k.memory.grow(1) * 65536
if (process.argv[3] === 'limit') {
    assert.equal(k.laser_ce_probe_command_limit(out), 0)
    assert.equal(new DataView(k.memory.buffer).getUint32(out, true), 1)
} else {
    require('node:child_process').execFileSync(process.execPath, [
        '--wasm-max-mem-pages=4', __filename, process.argv[2], 'limit',
    ])
}
