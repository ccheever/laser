const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([kind,id,x,y,ms,names,reason]) {
  const message = Buffer.from(reason ?? '')
  const label = Buffer.from(id)
  const data = Buffer.from(names.join(''))
  const extra = ptr + 136 + label.length + data.length + names.length*8 + message.length - api.memory.buffer.byteLength
  if(extra>0) api.memory.grow(Math.ceil(extra/65536))
  const b = Buffer.from(api.memory.buffer)
  let cursor=ptr+8
  function input(bytes) {
    const p=cursor
    b.writeUInt32LE(p+8,p)
    b.writeUInt32LE(bytes.length,p+4)
    bytes.copy(b,p+8)
    cursor+=8+Math.ceil(bytes.length/8)*8
    return p
  }
  const who = input(label), text = input(data), keys = cursor
  b.writeUInt32LE(keys+8,keys)
  b.writeUInt32LE(names.length,keys+4)
  let offset=0
  names.forEach((v,i)=>{
    const bytes=Buffer.byteLength(v)
    b.writeUInt32LE(bytes,keys+8+i*8)
    b.writeUInt32LE(offset,keys+12+i*8)
    offset+=bytes
  })
  const dst=keys+8+names.length*8
  b.writeUInt32LE(dst+8,dst)
  const n=message.length
  for (const cap of n ? [n-1,n] : [1]) {
    b.writeUInt32LE(cap,dst+4)
    b.fill(33,dst+8,dst+10+n)
    const result=kind===0n ?
      api.laser_lo_units_every(x,y,+(ms!==null),ms??0n,who,text,dst,ptr) :
      api.laser_lo_units_margin(+(kind===2n),x,y,who,keys,text,dst,ptr)
    assert.equal(result,0)
    assert.equal(b.readBigUInt64LE(ptr),BigInt(n))
    assert.deepEqual(b.subarray(dst+8,dst+8+n),cap<n ? Buffer.alloc(n,33) : message)
    assert.equal(b[dst+8+n],33)
  }
}
function invalid() {
  const b=Buffer.from(api.memory.buffer)
  const text=ptr+8,idx=ptr+24,dst=ptr+40
  for (const p of [text,idx,dst]) {
    b.writeUInt32LE(p+8,p)
    b.writeUInt32LE(p===dst ? 0 : 1,p+4)
  }
  b.writeUInt8(255,text+8)
  b.writeBigUInt64LE(1n,idx+8)
  assert.equal(api.laser_lo_units_every(1n,1n,1,3001n,text,text,dst,ptr),0)
  assert.equal(b.readBigUInt64LE(ptr),0xffffffffffffffffn)
  assert.equal(api.laser_lo_units_margin(0,1n,0n,text,idx,text,dst,ptr),0)
  assert.equal(b.readBigUInt64LE(ptr),0xffffffffffffffffn)
}
invalid()
let count=0
for(const file of process.argv.slice(3)) {
  for(const s of fs.readFileSync(file,'utf8').trim().split('\n')) {
    check(JSON.parse(s,(k,v,c)=>typeof v==='number'?BigInt(c.source):v))
    count++
  }
}
assert(count>0)
console.log(count)
