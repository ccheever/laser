const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([ordinary,count,rows,keys,owners,text,kinds,expected,events]) {
  const offset=6+2*count
  const size=offset+keys.length+2*owners.length
  const room=ptr+8*(rows.length+keys.length+owners.length)+Buffer.byteLength(text)+(size+1)*8+144-api.memory.buffer.byteLength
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


  const p=input(rows,true), q=input(keys,true), r=input(owners,true), t=input(Buffer.from(text))
  const temp=cursor, out=cursor+8
  for(let i=0;i<kinds.length;i++){
    const span=BigInt(rows[i*3+1])
    b.writeUInt32LE(q+8+8*Number(span>>32n),temp)
    b.writeUInt32LE(Number(span&0xffffffffn),temp+4)
    assert.equal(api.laser_lo_units_event_kind(rows[i*3],temp,t,ptr),0)
    assert.equal(b.readUInt32LE(ptr),kinds[i])
  }
  const slot=i=>b.readBigUInt64LE(out+8+i*8)
  b.writeUInt32LE(out+8,out)
  b.fill(33,out+8,out+8+8*(size+1))
  const call=n=>{
    b.writeUInt32LE(n,out+4)
    assert.equal(api.laser_lo_units_endpoints(ordinary,count,p,q,r,t,out,ptr),0)
    assert.equal(b.readBigUInt64LE(ptr),BigInt(size))
  }
  call(size-1)
  for(let i=0;i<=size;i++) assert.equal(slot(i),0x2121212121212121n)
  for(const fill of [33,0]) {
    b.fill(fill,out+8,out+8+8*size)
    call(size)
    assert.equal(slot(size),0x2121212121212121n)
    for(let i=0;i<expected.length;i++) assert.equal(slot(i),BigInt(expected[i]),'field '+i+' '+text)
    for(let i=0;i<events.length;i++) assert.equal(slot(i+offset),BigInt(events[i]),'event '+i)
  }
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
