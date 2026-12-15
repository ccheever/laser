const fs = require("node:fs")
const assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("generator.wasm"))).exports
const input = fs.readFileSync("format.json")
const result = api.memory.grow(Math.ceil((7 * input.length + 66000) / 65536)) * 65536
const mem = Buffer.from(api.memory.buffer)
let ptr = result + 128
let header = result + 8
function slice(size, width = 1) {
    mem.writeUInt32LE(ptr, header)
    mem.writeUInt32LE(size, header+4)
    ptr += (size * width + 7) & ~7
    header += 8
    return header - 8
}
const src = slice(input.length)
input.copy(mem, mem.readUInt32LE(src))
const ends = slice(input.length,4)
const canonical = slice(input.length)
const tmp = slice(input.length+64)
const dst = slice(65536)
function emit(cap) {
    mem.writeUInt32LE(cap,dst+4)
    assert.equal(api.laser_plan_write_table_ids(src,ends,canonical,tmp,dst,result),0)
    return mem.readUInt32LE(result)
}
const size = emit(65536)
assert.ok(size>0)
const at = mem.readUInt32LE(dst)
const bytes = Buffer.from(mem.subarray(at,at+size))
mem.fill(0xa5,at,at+size+1)
assert.equal(emit(size-1),0)
assert.equal(mem[at+size-1],0xa5)
assert.equal(emit(size),size)
assert.deepEqual(mem.subarray(at,at+size),bytes)
assert.equal(mem[at+size],0xa5)
fs.writeFileSync("layout.bin",bytes)
