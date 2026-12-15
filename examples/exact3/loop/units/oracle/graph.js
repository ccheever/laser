const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([starts,edges,root,visits,answer]) {
  const size=starts.length*2
  const p=ptr+8, q=p+8+starts.length*4, r=q+8+edges.length*4+(starts.length+edges.length)%2*4
  const extra=r+8+8*(size+1)-api.memory.buffer.byteLength
  if(extra>0) api.memory.grow(Math.ceil(extra/65536))
  const b=Buffer.from(api.memory.buffer)
  for(const [at,words] of [[p,starts],[q,edges]]) {
    b.writeUInt32LE(at+8,at)
    b.writeUInt32LE(words.length,at+4)
    words.forEach((v,i)=>b.writeUInt32LE(v,at+8+i*4))
  }
  b.writeUInt32LE(r+8,r)
  b.fill(33,r+8,r+8+8*(size+1))
  const cell=i=>Buffer.from(api.memory.buffer).readBigUInt64LE(r+8+i*8)
  for(const len of [size-1,size]) {
    if(len<0) continue
    Buffer.from(api.memory.buffer).writeUInt32LE(len,r+4)
    assert.equal(api.laser_lo_units_closure(p,q,root,r,ptr),0)
    assert.equal(Buffer.from(api.memory.buffer).readBigUInt64LE(ptr),BigInt(size))
    for(let i=len<size?0:size;i<=size;++i) assert.equal(cell(i),0x2121212121212121n)
  }
  if(size>0) {
    assert.equal(cell(0),BigInt(answer.length))
    assert.equal(cell(1),BigInt(visits))
    answer.forEach((v,i)=>assert.equal(cell(i+2),BigInt(v)))
  }
}
function replay() {
  check([[],[],0,0,[]])
  check([[0,1],[0],1,0,[]])
  let count=0
  for(const file of process.argv.slice(3)) {
    for(const line of fs.readFileSync(file,'utf8').trim().split('\n')) {
      check(JSON.parse(line))
      count++
    }
  }
  assert(count>0)
  console.log(count)
}
require('node:vm').runInNewContext('replay()', {replay}, {timeout: 5000})
