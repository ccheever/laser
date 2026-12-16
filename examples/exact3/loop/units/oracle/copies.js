const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([rows,keys,items,text,steps,visits],error=0) {
  const n=rows.length/5, m=items.length/5
  const offset=2+2*n+2*m
  const size=offset+2*n
  const width=1+8*n
  const room=ptr+8*(rows.length+keys.length+items.length)+Buffer.byteLength(text)+(size+width+2)*8+144-api.memory.buffer.byteLength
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



  const p=input(rows,true), q=input(keys,true), r=input(items,true), t=input(Buffer.from(text))
  const out=cursor, state=out+16+8*size
  const slot=i=>b.readBigUInt64LE(out+8+i*8)
  b.writeUInt32LE(out+8,out)
  b.writeUInt32LE(state+8,state)
  b.fill(33,out+8,out+8+8*(size+1))
  b.fill(33,state+8,state+8+8*(width+1))
  const call=(nwords,nstate,checked)=>{
    b.writeUInt32LE(nwords,out+4)
    b.writeUInt32LE(nstate,state+4)
    assert.equal(api.laser_lo_units_copies(p,q,r,t,checked,out,state,ptr),0)
    return b.readUInt32LE(ptr)
  }
  assert.equal(call(size-1,width,1),1)
  assert.equal(call(size,width-1,1),1)
  for(let i=0;i<=size;i++) assert.equal(slot(i),0x2121212121212121n)
  for(let i=0;i<=width;i++) assert.equal(b.readBigUInt64LE(state+8+8*i),0x2121212121212121n)
  if(keys.length>0){
    b.writeUInt32LE(keys.length-4,q+4)
    assert.equal(call(size,width,1),1)
    b.writeUInt32LE(keys.length,q+4)
  }
  for(const checked of [1,0]){
    const code=call(size,width,checked)
    assert.equal(code,checked||error===4 ? error : 0)
    if(code!==0) continue
    assert.equal(slot(size),0x2121212121212121n)
    assert.equal(b.readBigUInt64LE(state+8+8*width),0x2121212121212121n)
    assert.equal(slot(0),BigInt(steps))
    assert.equal(slot(1)*2n,BigInt(visits.length))
    for(let i=0;i<visits.length;i++) assert.equal(slot(i+offset),BigInt(visits[i]),'visit '+i)
  }
}
const none=0xffffffffffffffffn
check([[none,1,1,none,0,none,0x100000001,1,1,0],[1,none,none,6,1,none,none,6],[],'ab',6,[]],3)
check([[none,1,1,1,0],[7,none,none,0],[],'copied/',1,[]],4)
// The first row is a whole-table reader. The second matches the
// declaration for copied/x:a and overflows only in the nested walk.
check([[none,1,1,none,0,none,0x100000001,1,1,0],
       [1,none,none,6,0x20000000a,0x200000008,none,2],
       [0x200000008,0xb00000001,0x100000001,none,none],
       'abcopied/x:a',12,[1,0]],3)
// The same failure reached through a dotted prefix must propagate too.
check([[none,1,1,none,0,none,0x100000001,1,1,0],
       [1,none,none,6,0x20000000c,0x200000008,none,2],
       [0x200000008,0xb00000001,0x100000001,none,none],
       'abcopied/x:a.b',14,[1,0]],3)
check([[none,1,1,1,0],[7,7,none,0],[],'copied/',1,[]],4)
let count=0
for(const file of process.argv.slice(3)) {
  for(const line of fs.readFileSync(file,'utf8').split('\n').filter(Boolean)) {
    check(JSON.parse(line,(k,v,ctx)=>typeof v==='number' ? BigInt(ctx.source) : v))
    count++
  }
}
assert(count>0)
console.log(count)
