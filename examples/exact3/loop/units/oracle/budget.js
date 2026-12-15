const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
let offset
function slice(data, size) {
  const descriptor = offset
  offset += 8
  const p = offset
  offset += 8*Math.ceil(data.length*size/8)
  if (offset>api.memory.buffer.byteLength)
    api.memory.grow(Math.ceil((offset-api.memory.buffer.byteLength)/65536))
  const b = Buffer.from(api.memory.buffer)
  b.writeUInt32LE(p, descriptor)
  b.writeUInt32LE(data.length, descriptor+4)
  if (size===8) data.forEach((v,i)=>b.writeBigUInt64LE(v,p+8*i))
  else data.copy(b,p)
  return descriptor
}
function start(r,t,c) {
  assert.equal(api.laser_lo_units_price_start(r,t,c,ptr),0)
  return Number(Buffer.from(api.memory.buffer).readBigUInt64LE(ptr))
}
function event(rows,cells,p,i,enter,checked=true) {
  assert.equal(api.laser_lo_units_price_event(rows,Number(p),Number(i),Number(enter),checked,cells,ptr),0)
  return Buffer.from(api.memory.buffer).readUInt32LE(ptr)
}
function word(c,i) {
  return Buffer.from(api.memory.buffer).readBigUInt64LE(c+8+8*i)
}
// The sorted order and the range tree are private K invariants.
function shape(rows,text,c) {
  const size=rows.length/5, seen=new Set()
  const bytes=Buffer.from(text)
  const span=s=>{
    const i=Number(s>>32n)
    return bytes.subarray(i,i+Number(s&0xffffffffn))
  }
  const lookup=[]
  for(let i=0;i<size;i++) {
    const at=1+6*i
    for(let k=0;k<3;k++) assert.equal(word(c,at+k),0n)
    const rank=Number(word(c,at+5))
    assert(rank<size && !seen.has(rank))
    seen.add(rank)
    lookup[rank]=i
  }
  for(let k=1;k<size;k++) {
    const a=lookup[k-1], b=lookup[k]
    let order=0
    for(let j=0;j<2 && !order;j++) {
      const x=rows[5*a+j], y=rows[5*b+j]
      if(x!==y) order=x===max?-1:y===max?1:Buffer.compare(span(x),span(y))
    }
    assert(order<0 || (order===0 && a<b))
  }
  for(let k=0;k<size*2;k++) assert.equal(word(c,1+6*size+k),0n)
}
function verifyTree(c,n) {
  const tree=1+6*n
  if(n>0) assert.equal(word(c,tree),0n)
  for(let i=1;i<n;i++) {
    const a=word(c,tree+2*i), b=word(c,tree+2*i+1)
    assert.equal(word(c,tree+i),a>b?a:b)
  }
  for(let i=0;i<n;i++) {
    const at=1+6*i
    const leaf=tree+n+Number(word(c,at+5))
    assert.equal(word(c,leaf),word(c,at+1)===0n?0n:BigInt(i+1))
  }
}
function init(rows,text) {
  offset=ptr+8
  const n=rows.length/5
  const r=slice(rows,8), t=slice(Buffer.from(text),1)
  const size=8*n+1
  const c=slice(Array(size+1).fill(77n),8)
  const b=Buffer.from(api.memory.buffer)
  b.writeUInt32LE(size-1,c+4)
  assert.equal(start(r,t,c),size)
  for (let k=0;k<=size;k++) assert.equal(word(c,k),77n)
  assert.equal(event(r,c,0,0,1),1)
  b.writeUInt32LE(size,c+4)
  assert.equal(start(r,t,c),size)
  assert.equal(word(c,size),77n)
  assert.equal(word(c,0),0n)
  shape(rows,text,c)
  assert.equal(event(r,c,0,n,1),1)
  if (n>0) assert.equal(event(r,c,0,0,0),2)
  return {r,c,size}
}
function check([rows,text,events]){
  const {r,c,size}=init(rows,text)
  for (const [pos,index,enter,sum,begin,depth,coverage] of events) {
    const at=1+6*Number(index)
    assert.equal(event(r,c,pos,index,enter),0)
    verifyTree(c,rows.length/5)
    assert.equal(word(c,0),sum)
    if (depth>0n) assert.equal(word(c,at),begin)
    assert.equal(word(c,at+1),depth)
    assert.equal(word(c,at+2),coverage)
    assert.equal(word(c,size),77n)
  }
  return events.length
}
const max=0xffffffffffffffffn
// A mutated loop may stop making progress inside a Wasm call.
function replay() {
  const {r,c,size}=init([max,1n,1n,max,0n,max,0x100000001n,0n,0n,1n],"ab")
  assert.equal(event(r,c,3,0,1),0)
  const snapshot=()=>Array.from({length:size},(_,i)=>word(c,i))
  const before=snapshot()
  assert.equal(event(r,c,2,0,0),2)
  assert.deepEqual(snapshot(),before)
  assert.equal(event(r,c,3,1,1),3)
  assert.deepEqual(snapshot(),before)
  assert.equal(event(r,c,3,1,1,false),0)
  assert.equal(word(c,0),0n)
  assert.equal(event(r,c,3,0,0,false),0)
  assert.equal(word(c,0),1n)
  let count=0
  for (const path of process.argv.slice(3)) {
    for (const row of fs.readFileSync(path,'utf8').trim().split('\n')) {
      try {
        count+=check(JSON.parse(row,(k,v,ctx)=>typeof v==='number'?BigInt(ctx.source):v))
      } catch (e) { console.error(row.slice(0,320)); throw e }
    }
  }
  assert(count>0)
  console.log(count)
}
require('node:vm').runInNewContext('replay()', {replay}, {timeout: 5000})
