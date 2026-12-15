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
  if(size===8) data.forEach((v,i)=>buf().writeBigUInt64LE(BigInt(v),d+8+i*8))
  else if(size===4) data.forEach((v,i)=>buf().writeUInt32LE(v,d+8+i*4))
  else data.copy(buf(),d+8)
  return d
}
function run([kind,words,text,visits,message]) {
  offset=ptr+8
  const w=loan(words,8), bytes=Buffer.from(text), t=loan(bytes)
  const capacity=2+words.length
  const s=loan(Array(capacity+1).fill(77),4)
  const cell=i=>buf().readUInt32LE(s+8+4*i)
  const validate=k=>{
    assert.equal(api.laser_lo_units_flags(k,w,t,s,ptr),0)
    return buf().readUInt32LE(ptr)
  }
  for(const size of [0,1,capacity-1]) {
    resize(s,size)
    assert.equal(validate(kind),4)
  }
  resize(s,capacity)
  assert.equal(validate(3),3)
  for(let i=0;i<=capacity;i++) assert.equal(cell(i),77)
  const code=validate(kind)
  assert.equal(cell(capacity),77)
  function word(i) {
    const span=BigInt(words[i]), start=Number(span>>32n)
    return bytes.subarray(start,start+Number(span&0xffffffffn))
  }
  const expected=Buffer.from(visits)
  let pos=0, last=-1
  assert(cell(1)<=words.length)
  for(let j=0;j<cell(1);j++) {
    const index=cell(j+2)
    assert(index>last && index<words.length)
    last=index
    const n=expected.readUInt32LE(pos)
    pos+=4
    assert.deepEqual(word(index),expected.subarray(pos,pos+n))
    pos+=n
  }
  assert.equal(pos,expected.length)
  if(!message.length) {
    assert.equal(code,0)
    assert.equal(cell(0),0xffffffff)
    return
  }
  assert(code===1 || code===2)
  assert(cell(0)>last && cell(0)<words.length)
  const bad=loan(word(cell(0)))
  const n=message.length, d=loan(Buffer.alloc(n+1,33))
  const render=()=>{
    assert.equal(api.laser_lo_units_flag_message(kind,code,bad,d,ptr),0)
    return Number(buf().readBigUInt64LE(ptr))
  }
  resize(d,n-1)
  assert.equal(render(),n)
  assert.deepEqual(buf().subarray(d+8,d+9+n),Buffer.alloc(n+1,33))
  resize(d,n)
  assert.equal(render(),n)
  assert.deepEqual(buf().subarray(d+8,d+8+n),Buffer.from(message))
  assert.equal(buf()[d+8+n],33)
}
function main() {
  let count=0
  for(const file of process.argv.slice(3)) {
    for(const line of fs.readFileSync(file,'utf8').trim().split('\n')) {
      run(line.split('\t').map(s=>JSON.parse(s)))
      count++
    }
  }
  offset=ptr+8
  for(const [kind,status] of [[3,1],[0,0],[1,3],[2,4]]) {
    const s=loan(Buffer.alloc(0)),d=loan(Buffer.alloc(1))
    assert.equal(api.laser_lo_units_flag_message(kind,status,s,d,ptr),0)
    assert.equal(buf().readBigUInt64LE(ptr),0n)
  }
  assert(count>0)
  console.log(count)
}
require('node:vm').runInNewContext('main()', {main}, {timeout: 5000})
