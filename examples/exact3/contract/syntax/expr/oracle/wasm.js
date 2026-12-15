const assert = require('node:assert/strict')
const fs = require('node:fs')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('joined.wasm'))).exports
const heap=api.memory.grow(2)*65536
const mem=Buffer.from(api.memory.buffer)
const slice=(at,ptr,b,size)=>{
  mem.writeUInt32LE(ptr,at)
  mem.writeUInt32LE(b.length/size,at+4)
  mem.set(b,ptr)
  return at
}
let n=0
for(const line of fs.readFileSync('vectors.txt','utf8').trimEnd().split('\n')){
  const [a,b,c]=line.split(' ').map(x=>Buffer.from(x,'hex'))
  const words=slice(heap,heap+64,a,4)
  const text=slice(heap+8,heap+65536,b,1)
  for(let i=0;i<c.length;i++)for(let mode=0;mode<5;mode++){
    assert.equal(api.laser_cs_ex_look(mode,i,words,text,heap+16),0)
    assert.equal(mem[heap+16],(c[i]>>mode)&1)
    n++
  }
}
console.log(n,'wasm observations')
