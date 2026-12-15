// A local fixed record array has no mutable slice. Lend actual writable
// rows at the Wasm ABI and compare every byte after each insertion.
const assert = require("node:assert/strict")
const fs = require("node:fs")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const p = w.memory.grow(1) * 65536
const mem = new Uint8Array(w.memory.buffer)
const dv = new DataView(w.memory.buffer)
const write = (a,b) => dv.setUint32(a,b,true)
const table = p+64, pool = p+128, key = p+192, result = p+32
function add(count, length, text, at, expected) {
  mem.set(Buffer.from(text), key)
  write(p,table)
  write(p+4,count)
  write(p+8,pool)
  write(p+12,length)
  write(p+16,key)
  write(p+20,text.length)
  const before = mem.slice(table,key)
  write(result,99)
  assert.equal(w.laser_ibx_name_add(p,p+8,p+16,at,result),0)
  assert.equal(dv.getUint32(result,true),expected)
  if (expected === 0xffffffff) assert.deepEqual(mem.slice(table,key),before)
}
add(0,1,"b",0,0xffffffff)
add(1,0,"b",0,0xffffffff)
add(1,1,"b",1,0xffffffff)
add(1,1,"b",0,0)
add(2,2,"a",0,1)
add(3,4,"az",1,2)
add(4,4,"",0,3)
add(5,5,"z",4,4)
assert.deepEqual(Array.from(new Uint32Array(mem.buffer,table,15)),[4,0,3,1,1,1,2,2,2,0,1,0,4,1,4])
assert.deepEqual(mem.slice(pool,pool+6),Uint8Array.from([98,97,97,122,122,0]))
