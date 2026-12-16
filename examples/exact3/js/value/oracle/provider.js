// The module can grow its own arenas, so refresh the output views after every call.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const e = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const src = fs.readFileSync(process.argv[3])
const base = e.memory.grow(Math.ceil((64 + 2*src.length)/65536))*65536
const data = base + 64
const dst = data + src.length
new Uint8Array(e.memory.buffer,data,src.length).set(src)
let at = 0, cases = 0
function word() { at+=4; return src.readUInt32LE(at-4) }
function span(view,slot) {
  const n=word()
  view.setUint32(base+slot,data+at,true)
  view.setUint32(base+slot+4,n,true)
  at+=n
}
while (at<src.length) {
  const op=src[at++], root=word(), result=src.readBigUInt64LE(at)
  at+=8
  const view=new DataView(e.memory.buffer)
  span(view,0)
  span(view,8)
  const n=word()
  assert.equal(Number(result&0xffffffffn),n)
  view.setUint32(base+16,dst,true)
  view.setUint32(base+20,n,true)
  assert.equal(e.laser_jv_provider(op,root,base,base+8,base+16,base+24),0,cases)
  assert.equal(new DataView(e.memory.buffer).getBigUint64(base+24,true),result,cases)
  assert.deepEqual(Buffer.from(e.memory.buffer,dst,n),src.subarray(at,at+n),cases)
  at+=n
  ++cases
}
assert.equal(at,src.length)
console.log(JSON.stringify({vectors:cases}))
