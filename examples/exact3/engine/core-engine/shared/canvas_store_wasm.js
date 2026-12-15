const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const page = k.memory.grow(3) * 65536
if (process.argv[3] === 'limit') {
    const view = new DataView(k.memory.buffer)
    view.setUint32(page, page + 16, true)
    view.setUint32(page + 4, 48000, true)
    assert.equal(k.laser_ce_probe_canvas_limit(page, page + 8), 0)
    assert.equal(view.getUint32(page + 8, true), 1)
} else {
    require('node:child_process').execFileSync(process.execPath, [
        '--wasm-max-mem-pages=' + k.memory.buffer.byteLength / 65536, __filename, process.argv[2], 'limit',
    ])
}
