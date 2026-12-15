const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([name,looked,owner,prose,keys,a,z,text,result]) {
  const size=8*keys.length+Buffer.byteLength(text)+Buffer.byteLength(name)+Buffer.byteLength(owner||'')+256
  const room=ptr+size-api.memory.buffer.byteLength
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


  const path=input(Buffer.from(name)), who=input(Buffer.from(owner || ''))
  const pkg=input(keys.slice(0,a),true), sources=input(keys.slice(a,z),true)
  const paths=input(keys.slice(z),true), pool=input(Buffer.from(text))
  function reply(phase,value) {
    assert.equal(api.laser_lo_units_declared(phase,Number(value),path,who,pkg,sources,paths,pool,ptr),0)
    return b.readUInt32LE(ptr)
  }
  assert.equal(reply(0,false),looked ? 1 : 0)
  if(looked) assert.equal(reply(1,owner!==null),prose!==null ? 2 : 0)
  if(prose!==null) assert.equal(reply(2,prose),result ? 3 : 0)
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
