const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([rows,text,expected]) {
  const size=2*rows.length
  const room=ptr+8*rows.length+Buffer.byteLength(text)+(size+1)*8+64-api.memory.buffer.byteLength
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

  const p=input(rows,true), q=input(Buffer.from(text)), out=cursor
  const slot=i=>b.readBigUInt64LE(out+8+i*8)
  b.writeUInt32LE(out+8,out)
  b.fill(33,out+8,out+8+8*(size+1))
  const call=n=>{
    b.writeUInt32LE(n,out+4)
    assert.equal(api.laser_lo_units_warning_order(p,q,out,ptr),0)
    assert.equal(b.readBigUInt64LE(ptr),BigInt(size))
  }
  if(size) call(size-1)
  for(let i=0;i<=size;i++) assert.equal(slot(i),0x2121212121212121n)
  call(size)
  assert.equal(slot(size),0x2121212121212121n)
  for(let i=0;i<expected.length;i++)
    assert.equal(slot(i),BigInt(expected[i]),'field '+i+' on '+JSON.stringify([rows,text,expected]))
  b.fill(0,out+8,out+8+8*size)
  call(size)
  for(let i=0;i<expected.length;i++) assert.equal(slot(i),BigInt(expected[i]))
}
let count=0
for(const file of process.argv.slice(3)) {
  for(const line of fs.readFileSync(file,'utf8').split('\n').filter(Boolean)) {
    check(JSON.parse(line))
    count++
  }
}
assert(count>0)
console.log(count)
