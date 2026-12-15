const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
const ret = new DataView(api.memory.buffer)
const rows = fs.readFileSync('oracle/inset.tsv', 'utf8').trim().split('\n')
for (const row of rows) {
    const [arg, mode, answer] = row.split('\t')
    assert.equal(api.laser_ce_inset_rgba(parseInt(arg, 16), mode === 'true', ptr), 0)
    assert.equal(ret.getUint32(ptr, true), parseInt(answer, 16))
}
console.log(rows.length)
