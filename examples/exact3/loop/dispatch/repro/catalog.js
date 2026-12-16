const fs=require('node:fs')
const assert=require('node:assert/strict')
const k=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('catalog.wasm'))).exports
for(const n of [1,65535,65536]){
  const size=5+28*n
  const ptr=k.memory.grow(Math.ceil((size*8+16)/65536))*65536
  const input=new BigUint64Array(k.memory.buffer,ptr+16,size)
  input[0]=BigInt(n)
  for(let i=0;i<n;i++)input[5+28*i+16]=0xffffffffffffffffn
  new Uint32Array(k.memory.buffer,ptr,2).set([ptr+16,size])
  const status=k.laser_load(ptr,ptr+8)
  const result=new BigUint64Array(k.memory.buffer,ptr+8,1)[0]
  console.log(n,status,String(result))
  assert.equal(status,0)
  assert.equal(result,n===65536?1n:0n)
}
