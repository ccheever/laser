const fs = require('node:fs')
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('probe.wasm'))).exports
const bytes = fs.readFileSync('input')
const ptr = wasm.memory.grow(2)*65536
const mem = new Uint8Array(wasm.memory.buffer)
const input = new DataView(wasm.memory.buffer)
const probe = wasm.laser_cp_display_probe || wasm.cp_display_probe
let count=0
for (let i=0;i<bytes.length;) {
  const n=bytes.readUInt32LE(i)
  i+=4
  mem.set(bytes.subarray(i,i+n),ptr+32)
  input.setUint32(ptr,ptr+32,true)
  input.setUint32(ptr+4,n,true)
  mem[ptr+12]=0
  const status=probe.length===2?probe(ptr,ptr+12):probe(ptr+32,n,ptr+12)
  if (status || mem[ptr+12]!==1) throw Error('packet '+count+' status '+status)
  count++
  i+=n
}
console.log(count+'/'+count+' passed')
