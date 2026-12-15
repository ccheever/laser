const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([ids,checks,rows,tools,builds,resources,names,text,expected,error]) {
  const tb=Buffer.from(text), answer=Buffer.from(error||'')
  const arrays=[checks,rows,tools,builds,resources,names]
  const n=1+3*checks.length
  const room=ptr+1024+tb.length+answer.length+arrays.reduce((total,x)=>total+x.length*8,0)+n*4-api.memory.buffer.byteLength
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
  const args=arrays.map(xs=>input(xs,true))
  const bytes=input(tb),cells=input(Buffer.alloc(n*4+4,33))
  function call(count){
    b.writeUInt32LE(count,cells+4)
    assert.equal(api.laser_lo_units_settings(...args,bytes,cells,ptr),0)
    return b.readBigUInt64LE(ptr)
  }
  assert.equal(call(n-1),0xffffffffffffffffn)
  assert(b.subarray(cells+8,cells+8+4*(n+1)).every(x=>x===33))
  const result=call(n)
  assert.equal(b.readUInt32LE(cells+8+4*n),0x21212121)
  if(error===null){
    assert.equal(result,0n)
    assert.deepEqual(Array.from({length:n-1},(_,i)=>b.readUInt32LE(cells+8+4*i)),expected)
    return
  }
  const code=Number(result&0xffffffffn)
  const index=Number(result>>32n)
  assert(code>=1 && code<=7)
  assert.equal(index!==0,[1,2,6,7].includes(code))
  const key=BigInt(index ? code===1 ? resources[2*(index-1)] : ids[index-1] : 0)
  const start=Number(key>>32n)
  const id=input(tb.subarray(start,start+Number(key&0xffffffffn)))
  const out=input(Buffer.alloc(answer.length+1,33))
  function message(len){
    b.writeUInt32LE(len,out+4)
    assert.equal(api.laser_lo_units_settings_message(code,id,out,ptr),0)
    assert.equal(b.readBigUInt64LE(ptr),BigInt(answer.length))
  }
  message(answer.length-1)
  assert(b.subarray(out+8,out+9+answer.length).every(x=>x===33))
  message(answer.length)
  assert.deepEqual(b.subarray(out+8,out+8+answer.length),answer)
  assert.equal(b[out+8+answer.length],33)
  // Codes outside 1..7 have no message and leave the buffer alone.
  for(const other of [0,8]) {
    b.fill(33,out+8,out+9+answer.length)
    b.writeUInt32LE(answer.length,out+4)
    assert.equal(api.laser_lo_units_settings_message(other,id,out,ptr),0)
    assert.equal(b.readBigUInt64LE(ptr),0n)
    assert(b.subarray(out+8,out+9+answer.length).every(x=>x===33))
  }
  // A quoted command that is not UTF-8 has no Rust spelling.
  if(code===1) {
    const bad=input([0xff])
    b.writeUInt32LE(answer.length+64,out+4)
    assert.equal(api.laser_lo_units_settings_message(code,bad,out,ptr),0)
    assert.equal(b.readBigUInt64LE(ptr),0xffffffffffffffffn)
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
