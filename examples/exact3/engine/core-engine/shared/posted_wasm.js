// Feed the same pinned Engine observations through the Wasm ABI.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const k = new WebAssembly.Instance(mod).exports
const ring = k.memory.grow(1) * 65536
const loan = ring + 8, src = loan + 8, out = src + 40, rows = out + 40
const mem = new DataView(k.memory.buffer)
const get = p => mem.getUint32(p, true)
const put = (p, value) => mem.setUint32(p, value, true)
put(loan, rows)
put(loan + 4, 16)
assert.equal(k.laser_ce_ring_new(ring), 0)
let count = 0
for (const line of fs.readFileSync('engine/oracle/cases.jsonl', 'utf8').trim().split('\n')) {
    const [tag, op, id, result, len] = JSON.parse(line)
    if (tag !== 'queue') continue
    if (op === 0) {
        put(src + 8, id)
        put(src + 28, id & 3)
        mem.setBigUint64(src + 32, BigInt(id) << 40n, true)
        assert.equal(k.laser_ce_ring_vacancy(ring, out), 0)
        const slot = get(out)
        assert.equal(k.laser_ce_ring_post(ring, loan, src, out), 0)
        assert.equal(get(out), slot)
        assert.equal(slot ? 3 : 4, result)
    } else {
        if (op === 1) {
            assert.equal(k.laser_ce_ring_take(ring, loan, out), 0)
        } else {
            assert.equal(op, 2)
            assert.equal(k.laser_ce_ring_read(ring, loan, result, out), 0)
        }
        assert.equal(get(out + 8), id)
        assert.equal(get(out + 28), id & 3)
        assert.equal(mem.getBigUint64(out + 32, true), BigInt(id) << 40n)
    }
    assert.equal(get(ring + 4), len)
    count++
}
assert(count > 0)
console.log(count)

if (process.argv[3] === 'contracts') {
    for (const [head, count] of [[16, 0], [0, 17]]) {
        for (const insert of [0, 1]) {
            assert.equal(k.laser_ce_probe_ring_contract(head, count, insert, out), 4)
        }
    }
}
