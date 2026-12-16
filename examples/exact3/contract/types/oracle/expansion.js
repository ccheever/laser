const {readFileSync} = require("node:fs")
const assert = require("node:assert/strict")
const {exports: k} = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.argv[2])))
const p = k.memory.grow(1) * 65536
for (let i=0;i<15;i++) {
  // Give normalization the same zeroed 4096-word scratch as native.
  const view = new DataView(k.memory.buffer)
  view.setUint32(p,p+16,true)
  view.setUint32(p+4,4096,true)
  view.setUint8(p+8,0)
  new Uint8Array(k.memory.buffer,p+16,32768).fill(0)
  assert.equal(k["laser_ct_expansion_"+i](p,p+8),0,"expansion trap "+i)
  assert.equal(new DataView(k.memory.buffer).getUint8(p+8),1,"expansion case "+i)
}
console.log(15)
