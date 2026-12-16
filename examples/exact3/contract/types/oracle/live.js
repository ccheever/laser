const fs = require("node:fs")
const assert = require("node:assert/strict")
const {exports:k} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])))
const p = k.memory.grow(1)*65536
const n = Object.keys(k).filter(x=>/^laser_ct_live_[0-9]+$/.test(x)).length
assert.ok(n>0)
let failed=0
for (let i=0;i<n;i++) {
  const m=new DataView(k.memory.buffer)
  m.setUint32(p,p+16,true)
  m.setUint32(p+4,4096,true)
  m.setUint32(p+8,0xffffffff,true)
  new Uint8Array(k.memory.buffer,p+16,32768).fill(0)
  const trap=k['laser_ct_live_'+i](p,p+8)
  const status=new DataView(k.memory.buffer).getUint32(p+8,true)
  if(trap||status) {
    console.error("live case",i,"trap",trap,"status",status)
    failed++
  }
}
assert.equal(failed,0)
console.log(n)
