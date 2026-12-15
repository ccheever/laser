import {readFileSync} from "node:fs"
import {strict as assert} from "node:assert"
import {gunzipSync} from "node:zlib"

const module = new WebAssembly.Module(readFileSync(process.env.TMPDIR + "/fs.wasm"))
assert.deepEqual(WebAssembly.Module.imports(module), [])
const k = new WebAssembly.Instance(module).exports
const data = gunzipSync(readFileSync("oracle/receipts.gz"))
const out = k.memory.buffer.byteLength
k.memory.grow(Math.ceil((data.length+32)/65536))
let tests = 0
for (const [name,fn] of Object.entries(k)) {
    if (!name.startsWith("laser_test_fs_")) continue
    new Uint8Array(k.memory.buffer)[out] = 0
    assert.equal(fn(out), 0, name)
    assert.equal(new Uint8Array(k.memory.buffer)[out], 1, name)
    tests++
}
console.log(tests, "wasm tests passed", k.laser_fs_replay.length)
let pos = 0, count = 0
while (pos < data.length) {
    const n = data.readUInt32LE(pos)
    pos += 4
    const mem = new Uint8Array(k.memory.buffer)
    mem[out] = 0
    mem.set(data.subarray(pos,pos+n),out+32)
    new Uint32Array(k.memory.buffer, out+8, 2).set([out+32,n])
    const args = k.laser_fs_replay.length === 2 ? [out+8,out] : [out+32,n,out]
    assert.equal(k.laser_fs_replay(...args), 0, "wasm status for "+count)
    assert.equal(new Uint8Array(k.memory.buffer)[out], 1, "wasm result for "+count)
    count++
    pos += n
}
assert.equal(pos,data.length)
assert.ok(tests && count)
console.log(count, "wasm receipts passed")
