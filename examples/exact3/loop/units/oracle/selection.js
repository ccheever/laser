const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([all,rows,keys,hits,text,events,gate,hourly,widened]) {
  const size=5+keys.length/2+rows.length
  const room=ptr+2048+size*8+hits.length+keys.length*8+rows.length+Buffer.byteLength(text)*3+
      events.reduce((n,e)=>n+32+8*e[4].length,0)-api.memory.buffer.byteLength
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
  const r=input(rows), k=input(keys,true), h=input(hits), t=input(Buffer.from(text))
  const s=input(Array(size+1).fill(42n),true)
  const cell=i=>b.readBigUInt64LE(s+8+8*i)
  function step(phase,value,closure) {
    const rc=api.laser_lo_units_select(phase,value,Number(all),r,k,h,t,closure,s,ptr)
    assert.equal(rc,0)
    return b.readUInt32LE(ptr)
  }
  const empty=input([],true)
  b.writeUInt32LE(size-1,s+4)
  assert.equal(step(0,0n,empty),0xffffffff)
  assert(Array.from({length:size+1},(_,i)=>cell(i)).every(x=>x===42n))
  b.writeUInt32LE(size,s+4)
  let next=step(0,0n,empty)
  for(const [op,i,j,answer,closure] of events) {
    assert.equal(next,op)
    assert.equal(cell(0),BigInt(op))
    if(op!==4) assert.equal(cell(1),BigInt(i))
    if(op>2) assert.equal(cell(2),BigInt(j))
    const saved=Buffer.from(b.subarray(s,s+8+size*8))
    assert.equal(step(99,0n,empty),op)
    assert.deepEqual(b.subarray(s,s+8+size*8),saved)
    next=step(op,BigInt(answer),input(closure,true))
  }
  assert.equal(next,0)
  assert.equal(cell(0),0n)
  assert.equal(cell(2),BigInt(rows.length))
  assert.equal(cell(size),42n)
  function message(kind,key) {
    const address=t+8+Number(key>>32n)
    const n=Number(key&0xffffffffn)
    const src=cursor,dst=cursor+8
    b.writeUInt32LE(address,src)
    b.writeUInt32LE(n,src+4)
    b.writeUInt32LE(dst+8,dst)
    const call=cap=>{
      b.writeUInt32LE(cap,dst+4)
      assert.equal(api.laser_lo_units_select_message(kind,src,dst,ptr),0)
      return Number(b.readBigUInt64LE(ptr))
    }
    const len=call(0)
    assert(len<=n+96)
    if(len){
      b.fill(33,dst+8,dst+8+len+1)
      assert.equal(call(len-1),len)
      assert(b.subarray(dst+8,dst+8+len+1).every(x=>x===33))
      assert.equal(call(len),len)
      assert.equal(b[dst+8+len],33)
    }
    return b.toString('utf8',dst+8,dst+8+len)
  }
  assert.equal(message(0,0n),'')
  const code=Number(cell(3))
  assert.equal(code?message(code,code===1?0n:BigInt(keys[2*Number(cell(4))])):null,widened)
  const g=[], q=[]
  for(let i=0;i<rows.length;i++){
    const item=Number(cell(5+keys.length/2+i))
    if(item===1)g.push(i)
    if(item===2)q.push([i,message(4,0n)])
    if(item>2)q.push([i,message(5,cell(item+2))])
  }
  assert.deepEqual(g,gate)
  assert.deepEqual(q,hourly)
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
