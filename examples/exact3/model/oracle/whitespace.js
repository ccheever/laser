const fs = require('node:fs')
const assert = require('node:assert/strict')
const moduleBytes = fs.readFileSync(process.env.S+'/model.wasm')
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const whites = new Set(fs.readFileSync('oracle/whitespace.txt','utf8').trim().split('\n').map(Number))
const ptr = (api.__heap_base.value+7)&~7
api.memory.grow(1)
const mem = Buffer.from(api.memory.buffer)
mem.writeUInt32LE(ptr+16,ptr)
let count=0
for(let cp=0;cp<=0x10ffff;cp++) {
  if(cp>=0xd800 && cp<0xe000)continue
  const n=mem.write(String.fromCodePoint(cp),ptr+48)
  mem.writeUInt32LE(n,ptr+4)
  for(let j=0;j<n;j++)mem.writeUInt32LE(mem[ptr+48+j],ptr+16+8*j)
  assert.equal(api.laser_model_spacing(ptr,ptr+8),0)
  assert.equal(mem.readUInt32LE(ptr+8),whites.has(cp)?n:0,cp.toString(16))
  count++
}
console.log('matched '+count+' Unicode scalars, '+whites.size+' whitespace')
