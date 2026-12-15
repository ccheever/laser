const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([command,visits,message]) {
  const width=Math.floor(command.length/2)+1
  const p=ptr+8,q=p+8+Math.ceil(command.length/8)*8,w=q+16+width*8
  const r=w+8+(width+8)*4
  const extra=r+12+message.length-api.memory.buffer.byteLength
  if (extra>0) api.memory.grow(Math.ceil(extra/65536))
  const b=Buffer.from(api.memory.buffer)
  for(const x of [p,q,w,r]) b.writeUInt32LE(x+8,x)
  b.writeUInt32LE(command.length,p+4)
  Buffer.from(command).copy(b,p+8)
  const step=(action,n,m)=>{
    b.writeUInt32LE(n,q+4)
    b.writeUInt32LE(m,w+4)
    assert.equal(api.laser_lo_units_command_step(action,p,q,w,ptr),0)
    return b.readUInt32LE(ptr)
  }
  b.fill(33,q+8,w)
  b.fill(33,w+8,r)
  assert.equal(step(0,width-1,width+7),12)
  assert.equal(step(0,width,width+6),12)
  assert(b.subarray(q+8,w).every(x=>x===33))
  assert(b.subarray(w+8,r).every(x=>x===33))
  let action=0,index=0
  for (;;) {
    const code=step(action,width,width+7)
    assert.equal(b.readUInt32LE(w-4),0x21212121)
    assert.equal(b.readUInt32LE(r-4),0x21212121)
    const start=b.readUInt32LE(w+8), len=b.readUInt32LE(w+12)
    assert(start<=command.length && len<=command.length-start)
    const word=b.subarray(p+8+start,p+8+start+len)
    if(code===11) {
      assert(index<visits.length)
      assert.deepEqual(word,Buffer.from(visits[index][0]))
      action=visits[index++][1] ? 1 : 2
      continue
    }
    assert.equal(index,visits.length)
    if (!message.length) {assert.equal(code,0);return}
    assert(code>=1 && code<=10)
    b.writeUInt32LE(p+8+start,p)
    b.writeUInt32LE(len,p+4)
    b.fill(33,r+8,r+9+message.length)
    for (const n of [message.length-1,message.length]) {
      b.writeUInt32LE(n,r+4)
      assert.equal(api.laser_lo_units_command_message(code,p,r,ptr),0)
      assert.equal(b.readBigUInt64LE(ptr),BigInt(message.length))
      assert.deepEqual(b.subarray(r+8,r+8+message.length),n===message.length ? Buffer.from(message) : Buffer.alloc(message.length,33))
      assert.equal(b[r+8+message.length],33)
    }
    return
  }
}
function replay() {
  const b=Buffer.from(api.memory.buffer)
  for(const x of [ptr+8,ptr+16]) {
    b.writeUInt32LE(ptr+24,x)
    b.writeUInt32LE(0,x+4)
  }
  for(const invalid of [0,11,12,0xffffffff]) {
    assert.equal(api.laser_lo_units_command_message(invalid,ptr+8,ptr+16,ptr),0)
    assert.equal(b.readBigUInt64LE(ptr),0n)
  }
  let count=0
  for(const path of process.argv.slice(3)) {
    for(const line of fs.readFileSync(path,'utf8').trim().split('\n')) {
      const row=JSON.parse(line)
      try {check(row)} catch(e) {console.error(Buffer.from(row[0]).toString());throw e}
      count++
    }
  }
  assert(count>0)
  console.log(count)
}
require('node:vm').runInNewContext('replay()', {replay}, {timeout: 5000})
