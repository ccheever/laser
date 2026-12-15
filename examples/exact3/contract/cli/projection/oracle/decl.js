// Run the syntax port on the original declarations. A damaged token
// extent must fail even when the input length stays unchanged.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const mod = new WebAssembly.Module(fs.readFileSync('verify.wasm'))
const w = new WebAssembly.Instance(mod).exports
const base = w.memory.grow(4) * 65536
const view = new DataView(w.memory.buffer)
const data = fs.readFileSync('decl.bin')
let checked = 0
function check(want) {
  view.setUint8(base+8,2)
  assert.equal(w.laser_cli_check_decl(base,base+8),0)
  assert.equal(view.getUint8(base+8),want)
}
for (let p=0;p<data.length;) {
  const size=data.readUInt32LE(p)
  p+=4
  assert.ok(p+size<=data.length)
  const record=new Uint8Array(w.memory.buffer,base+16,size)
  record.set(data.subarray(p,p+size))
  view.setUint32(base,base+16,true)
  view.setUint32(base+4,size,true)
  check(1)
  const firstRow=32+data.readUInt32LE(p)
  assert.ok(firstRow+12<=size)
  record[firstRow+8]^=1
  check(0)
  checked++
  p+=size
}
console.log(JSON.stringify({checked,corruptions_rejected:checked}))
