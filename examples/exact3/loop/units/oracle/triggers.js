const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
const buf = ()=>Buffer.from(api.memory.buffer)
let offset
function loan(data, size=1) {
  const d=offset
  offset+=8+8*Math.ceil(data.length*size/8)
  const extra=offset-api.memory.buffer.byteLength
  if(extra>0) api.memory.grow(Math.ceil(extra/65536))
  buf().writeUInt32LE(d+8,d)
  resize(d,data.length)
  if(size===8) data.forEach((v,i)=>set(d,i,v))
  else data.copy(buf(),d+8)
  return d
}
function resize(d,len) {buf().writeUInt32LE(len,d+4)}
function set(d,i,v) {buf().writeBigUInt64LE(BigInt(v),d+8+8*i)}
function words(d,n) {return Array.from({length:n},(_,i)=>Number(buf().readBigUInt64LE(d+8+8*i)))}
function message(id,path,expected) {
  offset=ptr+8
  const p=loan(Buffer.from(id)),q=loan(Buffer.from(path)),n=Buffer.byteLength(expected)
  const d=loan(Buffer.alloc(n+1,33))
  const render=()=>{
    assert.equal(api.laser_lo_units_trigger_message(p,q,d,ptr),0)
    return buf().readBigUInt64LE(ptr)
  }
  resize(d,n-1)
  assert.equal(render(),BigInt(n))
  assert.deepEqual(buf().subarray(d+8,d+9+n),Buffer.alloc(n+1,33))
  resize(d,n)
  assert.equal(render(),BigInt(n))
  assert.deepEqual(buf().subarray(d+8,d+8+n),Buffer.from(expected))
  assert.equal(buf()[d+8+n],33)
}
function driver(input) {
  offset=ptr+8
  const p=loan(input), s=loan(Array(18).fill(0),8), d=loan(Buffer.alloc(input.length+1,33))
  const r=loan(Array(6).fill(0),8)
  resize(d,0)
  function step(action,operation=2) {
    assert.equal(api.laser_lo_units_trigger_step(action,operation,p,s,d,r,ptr),0)
    return buf().readUInt32LE(ptr)
  }
  return {step,s,d,r,state:()=>words(s,18)}
}
function replay(rows,stats,dead) {
  const put=n=>{const b=Buffer.alloc(4);b.writeUInt32LE(n);return b}
  const input=Buffer.concat(rows.flatMap(([,path])=>[put(Buffer.byteLength(path)),Buffer.from(path)]))
  const {step,s,d,r,state}=driver(input)
  let op=step(0), cursor=0, seq=0, calls=0
  const ids=[]
  for(let i=0;i<rows.length;i++) {
    const path=rows[i][1]
    if(path!=='.' && !stats[calls++][1]) ids.push(i)
  }
  assert.equal(calls,stats.length)
  assert.equal(ids.length,dead.length)
  for(let i=-1;i<rows.length;i++) {
    if(i===-1 && !rows.length) break
    const grow=i===-1
    let size=input.length
    if(!grow) {
      size=Buffer.byteLength(rows[i][1])
      cursor+=4+size
      if(rows[i][1]==='.') continue
    }
    const snapshot=state()
    const expected=[grow?1:6,++seq,0,1,0,0,size,grow?0:cursor-size,grow?0:size,0,0]
    assert.equal(op,expected[0])
    assert.deepEqual(snapshot.slice(0,11),expected)
    assert.equal(snapshot[11],grow?3:4)
    assert.equal(snapshot[14],input.length-cursor)
    assert.equal(snapshot[15],0)
    assert.equal(snapshot[16],cursor)
    assert.equal(snapshot[17],i+1)
    set(r,0,seq); set(r,4,1)
    for(const [field,value] of [[0,seq+1],[3,1],[4,2]]) {
      set(r,field,value)
      assert.equal(step(1),op)
      assert.deepEqual(state(),snapshot)
      set(r,field,snapshot[field===0?1:field-1])
    }
    assert.equal(step(3),op)
    resize(r,5);assert.equal(step(1),op);resize(r,6)
    assert.deepEqual(state(),snapshot)
    if(grow) resize(d,input.length)
    else {
      const [path,exists]=stats[snapshot[13]]
      assert.equal(path,rows[i][1])
      set(r,2,exists?0:2)
    }
    op=step(1)
  }
  assert.equal(op,0)
  const final=state()
  assert.deepEqual(final.slice(11),[ids.length?1:0,ids.length*4,stats.length,0,ids.length?4:0,input.length,rows.length])
  assert.equal(step(1),0)
  assert.deepEqual(state(),final)
  assert.deepEqual(buf().subarray(d+8+ids.length*4,d+9+input.length),Buffer.alloc(input.length+1-ids.length*4,33))
  ids.forEach((id,j)=>assert.equal(buf().readUInt32LE(d+8+4*j),id))
  return ids
}
function contract() {
  const x=driver(Buffer.from([0,0,0,0]))
  resize(x.s,17);assert.equal(x.step(0),0xffffffff);resize(x.s,18)
  assert.equal(x.step(0,0),0)
  assert.equal(x.state()[15],1)
  assert.equal(x.state()[11],1)
  set(x.s,17,99)
  assert.equal(x.step(0),1)
  assert.equal(x.state()[17],0)
  set(x.r,0,1);set(x.r,4,1);set(x.r,2,1)
  assert.equal(x.step(1),0)
  assert.equal(x.state()[15],2)
  assert.equal(x.state()[11],1)
  assert.equal(x.step(0),1)
  assert.equal(x.step(2),0)
  assert.equal(x.state()[11],2)
  assert.equal(x.state()[15],0)
  for(const a of [[1],[1,2,3],[1,0,0,0],[1,0,0,0,46,1,1,1]]) {
    const x=driver(Buffer.from(a))
    resize(x.d,a.length)
    assert.equal(x.step(0),0)
    assert.equal(x.state()[15],3)
    assert.equal(x.state()[11],1)
  }
}
function main() {
  const part=process.argv[3]
  if(part!=='message') contract()
  if(part!=='step') {
    offset=ptr+8
    const i=loan(Buffer.from('id')),p=loan(Buffer.from([255])),dst=loan(Buffer.alloc(100))
    assert.equal(api.laser_lo_units_trigger_message(i,p,dst,ptr),0)
    assert.equal(buf().readBigUInt64LE(ptr),0xffffffffffffffffn)
  }
  let count=0
  for(const file of process.argv.slice(4)) {
    for(const line of fs.readFileSync(file,'utf8').trim().split('\n')) {
      const [rows,stats,dead]=JSON.parse(line)
      if(part!=='message') replay(rows,stats,dead)
      if(part!=='step') {
        let c=0,m=0
        for(const [id,path] of rows) {
          if(path!=='.' && !stats[c++][1]) message(id,path,dead[m++])
        }
        assert.equal(m,dead.length)
      }
      count++
    }
  }
  assert(count>0)
  console.log(count)
}
require('node:vm').runInNewContext('main()', {main}, {timeout: 5000})
