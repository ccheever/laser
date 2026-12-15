const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([assignments,words,expected]) {
  const values = [...assignments,...words].map(v=>Buffer.from(v))
  const p = ptr+8, q=p+8+assignments.length*8, r=q+8+words.length*8
  const extra=r+8+values.reduce((n,v)=>n+v.length,0)-api.memory.buffer.byteLength
  if(extra>0) api.memory.grow(Math.ceil(extra/65536))
  const b=Buffer.from(api.memory.buffer)
  for(const name of [p,q,r]) b.writeUInt32LE(name+8,name)
  b.writeUInt32LE(assignments.length,p+4)
  b.writeUInt32LE(words.length,q+4)
  let offset=0
  for(const [i,v] of values.entries()) {
    const at=i<assignments.length?p+8+i*8:q+8+(i-assignments.length)*8
    b.writeUInt32LE(v.length,at)
    b.writeUInt32LE(offset,at+4)
    v.copy(b,r+8+offset)
    offset+=v.length
  }
  b.writeUInt32LE(offset,r+4)
  assert.equal(api.laser_lo_units_game_step(p,q,r,ptr),0)
  assert.equal(b.readBigUInt64LE(ptr),BigInt(expected))
}
let count=0
for(const file of process.argv.slice(3)) {
  for(const line of fs.readFileSync(file,'utf8').trim().split('\n')) {
    check(JSON.parse(line))
    count++
  }
}
assert(count>0)
console.log(count)
