const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([[mask,sim,web,price],values,error]) {
  const b=Buffer.from(api.memory.buffer)
  const p=ptr+8
  function call(n) {
    b.writeUInt32LE(p+8,p)
    b.writeUInt32LE(n,p+4)
    assert.equal(api.laser_lo_units_limits(mask,BigInt(sim),BigInt(web),BigInt(price),p,ptr),0)
    return b.readUInt32LE(ptr)
  }
  b.fill(33,p+8,p+80)
  assert.equal(call(3),0xffffffff)
  assert(b.subarray(p+8,p+80).every(x=>x===33))
  const code=call(4)
  if(values){
    assert.equal(code,0)
    assert.deepEqual(Array.from({length:4},(_,i)=>b.readBigUInt64LE(p+8+8*i)),values.map(BigInt))
    assert.equal(b[p+40],33)
    return
  }
  assert(code>=1&&code<=3)
  const message=n=>{
    b.writeUInt32LE(n,p+4)
    assert.equal(api.laser_lo_units_limit_message(code,p,ptr),0)
    assert.equal(b.readUInt32LE(ptr),error.length)
  }
  message(error.length-1)
  assert(b.subarray(p+8,p+80).every(x=>x===33))
  message(error.length)
  assert.equal(b.toString('utf8',p+8,p+8+error.length),error)
  assert.equal(b[p+8+error.length],33)
  // Codes outside 1..3 have no message.
  for(const other of [0,4]) {
    b.fill(33,p+8,p+80)
    b.writeUInt32LE(error.length,p+4)
    assert.equal(api.laser_lo_units_limit_message(other,p,ptr),0)
    assert.equal(b.readUInt32LE(ptr),0)
    assert(b.subarray(p+8,p+80).every(x=>x===33))
  }
}
let count=0
for(const file of process.argv.slice(3)) {
  for(const line of fs.readFileSync(file,'utf8').split('\n').filter(Boolean)) {
    check(JSON.parse(line,(k,v,ctx)=>typeof v==='number'&&!Number.isSafeInteger(v) ? BigInt(ctx.source) : v))
    count++
  }
}
assert(count>0)
console.log(count)
