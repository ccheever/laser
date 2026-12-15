const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([command,bun,parsed,steps,calls,answer]) {
  const cmd=Buffer.from(command)
  const values=[],rows=[],words=[]
  let length=0
  function key(s) {
    const v=Buffer.from(s)
    const span=BigInt(length)<<32n|BigInt(v.length)
    values.push(v)
    length+=v.length
    return span
  }
  for(const [join,args] of steps??[]) {
    rows.push(join===null?0xffffffffffffffffn:key(join),BigInt(words.length)<<32n|BigInt(args.length))
    for(const word of args) words.push(key(word))
  }
  const p=ptr+8,q=p+8+Math.ceil(cmd.length/8)*8,w=q+8+8*rows.length,t=w+8+8*words.length
  const extra=t+8+length-api.memory.buffer.byteLength
  if(extra>0) api.memory.grow(Math.ceil(extra/65536))
  const b=Buffer.from(api.memory.buffer)
  for(const v of [p,q,w,t]) b.writeUInt32LE(v+8,v)
  b.writeUInt32LE(cmd.length,p+4)
  cmd.copy(b,p+8)
  for(const v of [q,w,t]) b.writeUInt32LE(0,v+4)
  function call(action) {
    assert.equal(api.laser_lo_units_chain(bun,action,p,q,w,t,ptr),0)
    return b.readBigUInt64LE(ptr)
  }
  let code=call(0n)
  if(parsed) {
    assert.equal(code,2n)
    for(const [v,list] of [[q,rows],[w,words]]) {
      b.writeUInt32LE(list.length,v+4)
      list.forEach((value,i)=>b.writeBigUInt64LE(value,v+8+8*i))
    }
    b.writeUInt32LE(length,t+4)
    Buffer.concat(values).copy(b,t+8)
    code=call(steps===null?3n:2n)
  }
  for(const [token,ok] of calls) {
    assert.equal(code,BigInt(token))
    code=call(ok?code:1n)
  }
  assert.equal(code,BigInt(answer))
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
