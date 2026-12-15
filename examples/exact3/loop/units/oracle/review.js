const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([id,prepare,ms,refusal,messages]) {
  const values = [refusal??'',id,prepare??''].map(s=>Buffer.from(s))
  const expected = Buffer.concat(messages.map(s=>{
    const v=Buffer.from(s)
    const header=Buffer.alloc(4)
    header.writeUInt32LE(v.length)
    return Buffer.concat([header,v])
  }))
  const end=ptr+96+values.reduce((n,v)=>n+v.length,0)+expected.length
  if(end>api.memory.buffer.byteLength) api.memory.grow(Math.ceil((end-api.memory.buffer.byteLength)/65536))
  const b=Buffer.from(api.memory.buffer)
  let at=ptr+8
  const [a,c,d]=values.map(v=>{
    const p=at
    b.writeUInt32LE(p+8,p)
    b.writeUInt32LE(v.length,p+4)
    v.copy(b,p+8)
    at+=8+Math.ceil(v.length/8)*8
    return p
  })
  b.writeUInt32LE(at+8,at)
  b.fill(0x99,at+8,at+9+expected.length)
  function call(n) {
    b.writeUInt32LE(n,at+4)
    assert.equal(api.laser_lo_units_violations(a,c,Number(prepare!==null),d,Number(ms!==null),BigInt(ms??0),at,ptr),0)
    assert.equal(b.readBigUInt64LE(ptr),BigInt(expected.length))
  }
  if(expected.length>0) {
    call(expected.length-1)
    assert(b.subarray(at+8,at+8+expected.length).every(x=>x===0x99))
  }
  call(expected.length)
  assert.deepEqual(b.subarray(at+8,at+8+expected.length),expected)
  assert.equal(b[at+8+expected.length],0x99)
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
