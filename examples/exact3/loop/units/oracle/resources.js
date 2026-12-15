const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
const buf = ()=>Buffer.from(api.memory.buffer)
let offset
function resize(d,len) {buf().writeUInt32LE(len,d+4)}
function loan(data, size=1) {
  const d=offset
  offset+=8+8*Math.ceil(data.length*size/8)
  const extra=offset-api.memory.buffer.byteLength
  if(extra>0) api.memory.grow(Math.ceil(extra/65536))
  buf().writeUInt32LE(d+8,d)
  resize(d,data.length)
  if(size===8) data.forEach((v,i)=>buf().writeBigUInt64LE(v,d+8+i*8))
  else if(size===4) data.forEach((v,i)=>buf().writeUInt32LE(Number(v),d+8+i*4))
  else data.copy(buf(),d+8)
  return d
}
function run([{ids,rows,names,members,text},limit,expected]) {
  offset=ptr+8
  const bytes=Buffer.from(text)
  const r=loan(rows,8), n=loan(names,8), m=loan(members,4), t=loan(bytes)
  const capacity=3+names.length
  const state=loan(Array(capacity+1).fill(77),4)
  const cell=i=>buf().readUInt32LE(state+8+i*4)
  const validate=()=>{
    assert.equal(api.laser_lo_units_resources(r,n,m,t,limit,state,ptr),0)
    return buf().readUInt32LE(ptr)
  }
  for(const size of [0,2,capacity-1]) {
    resize(state,size)
    assert.equal(validate(),6)
    for(let i=0;i<=capacity;i++) assert.equal(cell(i),77)
  }
  resize(state,capacity)
  const code=validate()
  assert.equal(cell(capacity),77)
  if(expected===null) {
    assert.equal(code,0)
    return
  }
  assert(code>=1 && code<=5)
  assert(cell(0)<ids.length)
  if(code<=2) assert.equal(cell(1),0xffffffff)
  else assert(cell(1)<names.length)
  if(code<=3) assert.equal(cell(2),0xffffffff)
  if(code===5) assert(cell(2)<ids.length)
  const id=loan(Buffer.from(ids[cell(0)]))
  const span=names[cell(1)]??0n
  const start=Number(span>>32n)
  const name=loan(bytes.subarray(start,start+Number(span&0xffffffffn)))
  const pub=loan(Buffer.from(ids[cell(2)]??''))
  const size=Buffer.byteLength(expected)
  const d=loan(Buffer.alloc(size+1,33))
  const render=()=>{
    assert.equal(api.laser_lo_units_resource_message(code,id,name,pub,d,ptr),0)
    return Number(buf().readBigUInt64LE(ptr))
  }
  resize(d,size-1)
  assert.equal(render(),size)
  assert.deepEqual(buf().subarray(d+8,d+9+size),Buffer.alloc(size+1,33))
  resize(d,size)
  assert.equal(render(),size)
  assert.equal(buf()[d+8+size],33)
  assert.deepEqual(buf().subarray(d+8,d+8+size),Buffer.from(expected))
}
function main() {
  let count=0
  for(const file of process.argv.slice(3)) {
    for(const line of fs.readFileSync(file,'utf8').trim().split('\n')) {
      run(JSON.parse(line,(k,v,ctx)=>typeof v==='number'?BigInt(ctx.source):v))
      count++
    }
  }
  offset=ptr+8
  for(const code of [0,6,0xffffffff]) {
    const s=loan(Buffer.alloc(0)), d=loan(Buffer.alloc(1))
    assert.equal(api.laser_lo_units_resource_message(code,s,s,s,d,ptr),0)
    assert.equal(buf().readBigUInt64LE(ptr),0n)
  }
  assert(count>0)
  console.log(count)
}
require('node:vm').runInNewContext('main()', {main}, {timeout: 5000})
