const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
if (api.laser_lo_test_manifest_size) {
  for (const root of [0,1,2,3,100,0xfffffffe,0xffffffff]) {
    for (const manifest of [0,1,2,0xffffffff,0xfffffffe,0xfffffffc,0xfffffffe-root]) {
      if(manifest<0) continue
      const size=root+manifest+Number(root!==1)
      assert.equal(api.laser_lo_test_manifest_size(root,manifest,ptr),0)
      const b=Buffer.from(api.memory.buffer)
      assert.equal(b.readBigUInt64LE(ptr),root===0||size>0xffffffff?0n:BigInt(size))
    }
  }
}
function check([root,count,requested,normalized,joined,answer,groups,names,expected]) {
  const values=[],rows=[],members=[],packages=[]
  let length=0
  function key(s) {
    const v=Buffer.from(s)
    const span=BigInt(length)<<32n|BigInt(v.length)
    values.push(v)
    length+=v.length
    return span
  }
  for(const [manifest,items] of groups) {
    rows.push(key(manifest),BigInt(members.length)<<32n|BigInt(items.length*2))
    for(const [file,name] of items) members.push(key(file),key(name))
  }
  for(const name of names) packages.push(key(name))
  function packed(list) {
    const b=Buffer.alloc(list.length*8)
    list.forEach((v,i)=>b.writeBigUInt64LE(v,8*i))
    return b
  }
  const inputs=[root,requested??'',normalized??'',answer??[],packed(rows),packed(members),
                packed(packages),Buffer.concat(values),Buffer.alloc(joined?.length??0,0xcc)].map(v=>Buffer.from(v))
  const extra=ptr+152+inputs.reduce((n,v)=>n+v.length,0)-api.memory.buffer.byteLength
  if(extra>0) api.memory.grow(Math.ceil(extra/65536))
  const b=Buffer.from(api.memory.buffer)
  let at=ptr+8
  const offsets=inputs.map((v,i)=>{
    const p=at
    b.writeUInt32LE(p+8,p)
    b.writeUInt32LE(i>=4&&i<7?v.length/8:v.length,p+4)
    v.copy(b,p+8)
    at+=8+Math.ceil(v.length/8)*8
    return p
  })
  const dst=offsets[8]
  function call(action,n=count) {
    assert.equal(api.laser_lo_units_membership(action,n,...offsets,ptr),0)
    return b.readBigUInt64LE(ptr)
  }
  b.writeUInt32LE(0,offsets[0]+4)
  assert.equal(call(0,1),0n)
  b.writeUInt32LE(root.length,offsets[0]+4)
  b[offsets[0]+8]=97
  assert.equal(call(0,1),0n)
  b[offsets[0]+8]=47
  assert.equal(call(4),0n)
  assert.equal(call(0,0xffffffff),0n)
  assert.equal(call(0),requested===null?0n:2n)
  if(requested===null) return
  if(joined===null) {
    assert.equal(call(1),0n)
    return
  }
  b.writeUInt32LE(joined.length-1,dst+4)
  assert.equal(call(1),BigInt(joined.length)<<32n|4n)
  assert(b.subarray(dst+8,dst+8+joined.length).every(x=>x===0xcc))
  b.writeUInt32LE(joined.length,dst+4)
  b[dst+8+joined.length]=0x99
  assert.equal(call(1),BigInt(joined.length)<<32n|3n)
  assert.deepEqual(b.subarray(dst+8,dst+8+joined.length),Buffer.from(joined))
  assert.equal(b[dst+8+joined.length],0x99)
  assert.equal(call(2),BigInt(expected))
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
