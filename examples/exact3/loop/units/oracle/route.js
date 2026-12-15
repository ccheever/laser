const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([gate,source,exempt,prepare,paths,pkg,replies,answer]) {
  const values=(pkg===null?paths:[...paths,pkg]).map(path=>Buffer.from(path))
  const p=ptr+8,q=p+8+values.length*8
  const extra=q+8+values.reduce((n,v)=>n+v.length,0)-api.memory.buffer.byteLength
  if(extra>0) api.memory.grow(Math.ceil(extra/65536))
  const b=Buffer.from(api.memory.buffer)
  for(const name of [p,q]) b.writeUInt32LE(name+8,name)
  b.writeUInt32LE(values.length,p+4)
  let offset=0
  for(const [i,v] of values.entries()) {
    b.writeUInt32LE(v.length,p+8+i*8)
    b.writeUInt32LE(offset,p+12+i*8)
    v.copy(b,q+8+offset)
    offset+=v.length
  }
  b.writeUInt32LE(offset,q+4)
  let action=0
  for(const [code,ok] of [...replies,[Number(answer),true]]) {
    assert.equal(api.laser_lo_units_route(action,gate,source,exempt,prepare,pkg!==null,p,q,ptr),0)
    assert.equal(b.readUInt32LE(ptr),code)
    action=ok?code:1
  }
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
