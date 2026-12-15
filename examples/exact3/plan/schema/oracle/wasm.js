const fs = require("node:fs")
const assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("schema.wasm"))).exports
const input = fs.readFileSync("format.json")
const base = api.memory.grow(48) * 65536
const mem = Buffer.from(api.memory.buffer)
let ptr = base + 128
let handle = base
function loan(len, width = 1) {
    const h = handle
    handle += 8
    mem.writeUInt32LE(ptr, h)
    mem.writeUInt32LE(len, h+4)
    ptr += (len*width+7) & ~7
    return h
}
const src = loan(input.length)
input.copy(mem, mem.readUInt32LE(src))
const ends = loan(input.length, 4)
const clean = loan(input.length)
const tmp = loan(input.length+64)
const dst = loan(2000000)
for (const [mode, file] of [[0,"typed.lsrk"],[1,"compat.rs"],[2,"constants.lsrk"]]) {
    assert.equal(api.laser_plan_schema_generate(src,mode,ends,clean,tmp,dst,handle), 0)
    const count = Number(mem.readBigInt64LE(handle))
    const start = mem.readUInt32LE(dst)
    if (process.argv[2] === "emit") fs.writeFileSync(file,mem.subarray(start,start+count))
    else assert.deepEqual(mem.subarray(start,start+count),fs.readFileSync(file))
    console.log(file,"matched",count)
}
