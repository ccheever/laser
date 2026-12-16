// FixedArray[Row,0] is not a K type. Exercise the exact empty-reader
// input through the Wasm ABI, including an empty destination.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
const data = new DataView(api.memory.buffer)
for (const offset of [0, 8, 16, 24]) {
    data.setUint32(ptr + offset, ptr + 32, true)
    data.setUint32(ptr + offset + 4, offset === 8 ? 1 : 0, true)
}
data.setBigUint64(ptr + 32, 9n, true)
data.setBigUint64(ptr + 40, 1n, true)
assert.equal(api.laser_ce_origin_preorder(ptr, ptr+8, ptr+16, 0, ptr+24, ptr+40), 0)
assert.equal(new DataView(api.memory.buffer).getBigUint64(ptr+40, true), 0n)
