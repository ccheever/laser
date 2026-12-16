const assert = require("node:assert/strict")
const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(mod).length, 0)
const api = new WebAssembly.Instance(mod).exports
const base = api.memory.grow(8) * 65536
const buf = Buffer.from(api.memory.buffer)
let end = base
function slice(data) {
    const p = end
    end += 8 + 8 * Math.ceil(data.length / 8)
    buf.writeUInt32LE(p + 8, p)
    buf.writeUInt32LE(data.length, p + 4)
    data.copy(buf, p + 8)
    return p
}
function call(name, ...args) {
    const result = end
    end += 8
    assert.equal(api["laser_lo_receipts_" + name](...args, result), 0, name)
    return buf.readBigUInt64LE(result)
}
const rows = JSON.parse(fs.readFileSync(process.argv[3]))
for (const [value, hex] of rows) {
    end = base
    const s = Buffer.from(value)
    const input = slice(s)
    const out = slice(Buffer.alloc(64,1))
    const need = BigInt(s.length + 8)
    const short = slice(Buffer.alloc(s.length + 7))
    assert.equal(call("component", input, short, out), need)
    assert.deepEqual(buf.subarray(out+8, out+72), Buffer.alloc(64,1))
    assert.equal(call("component", input, slice(Buffer.alloc(s.length+8)), out), need)
    assert.equal(buf.toString("ascii", out+8, out+72), hex)
}
const bad = 1n << 63n
end = base
const empty = slice(Buffer.alloc(0))
const dest = slice(Buffer.alloc(64))
assert.equal(call("component", empty, empty, slice(Buffer.alloc(63))), bad)
assert.equal(call("component", slice(Buffer.from([255])), empty, dest), bad)
console.log(rows.length)
