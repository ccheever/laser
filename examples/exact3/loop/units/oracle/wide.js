const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([rows,text,flags,ids,errors,total,steps],overflow=false) {
  const size=3+8*flags.length
  const room=ptr+8*rows.length+Buffer.byteLength(text)+flags.length+(size+1)*8+
             Math.max(0,...ids.map(x=>Buffer.byteLength(x)))*2+240-api.memory.buffer.byteLength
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
  const p=input(rows,true), q=input(Buffer.from(text)), r=input(flags.map(Number)), out=cursor
  const slot=i=>b.readBigUInt64LE(out+8+i*8)
  b.writeUInt32LE(out+8,out)
  b.fill(33,out+8,out+8+8*(size+1))
  const call=(n,checked)=>{
    b.writeUInt32LE(n,out+4)
    assert.equal(api.laser_lo_units_wide(p,q,r,checked,out,ptr),0)
    return b.readUInt32LE(ptr)
  }
  assert.equal(call(size-1,1),1)
  for(let i=0;i<=size;i++) assert.equal(slot(i),0x2121212121212121n)
  assert.equal(call(size,1),overflow ? 2 : 0)
  assert.equal(call(size,0),0)
  assert.equal(slot(size),0x2121212121212121n)
  assert.equal(slot(0),BigInt(total))
  assert.equal(slot(1),BigInt(steps))
  assert.equal(slot(2),BigInt(errors.length))
  const start=out+8+8*(size+1)
  for(const [i,error] of errors.entries()) {
    cursor=start
    const index=Number(slot(3+i))
    assert(index<ids.length)
    const id=input(Buffer.from(ids[index]))
    const expected=Buffer.from(error)
    const dst=cursor
    b.writeUInt32LE(dst+8,dst)
    for (const n of [expected.length-1,expected.length]) {
      b.writeUInt32LE(n,dst+4)
      b.fill(33,dst+8,dst+9+expected.length)
      assert.equal(api.laser_lo_units_wide_message(id,dst,ptr),0)
      assert.equal(b.readBigUInt64LE(ptr),BigInt(expected.length))
      const actual=b.subarray(dst+8,dst+8+expected.length)
      assert.deepEqual(actual,n<expected.length ? Buffer.alloc(expected.length,33) : expected)
      assert.equal(b[dst+8+expected.length],33)
    }
  }
}
const max=0xffffffffffffffffn
check([[max,1,1,max,0,max,4294967297,1,1,0],"ab",[2,2],["a","b"],[],0,2],true)
check([[max,1,1,max,0,max,1,1,max,0],"a",[2,2],["a","b"],[],max,2])
let count=0
for (const file of process.argv.slice(3)) {
  for (const line of fs.readFileSync(file,'utf8').trim().split('\n')) {
    check(JSON.parse(line,(k,v,c)=>typeof v==='number' ? BigInt(c.source) : v))
    count++
  }
}
assert(count>0)
console.log(count)
