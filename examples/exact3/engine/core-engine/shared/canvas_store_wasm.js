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
    const names = new WebAssembly.Instance(mod).exports
    const base = names.memory.grow(3) * 65536
    const input = new DataView(names.memory.buffer)
    input.setUint32(base, base + 16, true)
    input.setUint32(base + 4, 65536 * 2, true)
    for (let i = 0; i < 65536; i++) input.setUint16(base + 16 + i * 2, i, false)
    assert.equal(names.laser_ce_probe_names_limit(base, base + 8), 0)
    assert.equal(input.getUint32(base + 8, true), 1)
} else {
    require('node:child_process').execFileSync(process.execPath, [
        '--wasm-max-mem-pages=' + k.memory.buffer.byteLength / 65536, __filename, process.argv[2], 'limit',
    ])
}
