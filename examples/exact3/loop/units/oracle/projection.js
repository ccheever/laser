const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([keys,text,[count,ordinary,named]]) {
  const size=3+keys.length/2
  const room=ptr+128+size*8+keys.length*8+Buffer.byteLength(text)-api.memory.buffer.byteLength
  if (room>0) api.memory.grow(Math.ceil(room/65536))
  const b=Buffer.from(api.memory.buffer)
  let cursor=ptr+8
  function input(xs,word=false) {
    const p=cursor
    b.writeUInt32LE(p+8,p)
    b.writeUInt32LE(xs.length,p+4)
    if (word) xs.forEach((v,i)=>b.writeBigUInt64LE(BigInt(v),p+8+8*i))
    else Buffer.from(xs).copy(b,p+8)
    cursor+=8+(word ? 8*xs.length : 8*Math.ceil(xs.length/8))
    return p
  }
  const words=input(keys,true), bytes=input(Buffer.from(text))
  const s=input(Array(size+1).fill(42n),true)
  const cell=i=>b.readBigUInt64LE(s+8+8*i)
  function call(n) {
    b.writeUInt32LE(n,s+4)
    assert.equal(api.laser_lo_units_projection(words,bytes,s,ptr),0)
    assert.equal(b.readBigUInt64LE(ptr),BigInt(size))
  }
  call(size-1)
  assert(Array.from({length:size+1},(_,i)=>cell(i)).every(x=>x===42n))
  call(size)
  const wanted=[count,ordinary.length,ordinary.length+named.length,...ordinary,...named]
  for(let i=0;i<wanted.length;i++) assert.equal(cell(i),BigInt(wanted[i]))
  assert.equal(cell(size),42n)
}
let count=0
for(const file of process.argv.slice(3)) {
  for(const line of fs.readFileSync(file,'utf8').split('\n').filter(Boolean)) {
    check(JSON.parse(line,(k,v,ctx)=>typeof v==='number'&&!Number.isSafeInteger(v) ? BigInt(ctx.source) : v))
    count++
  }
}
assert(count>0)
console.log(count)
