const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([id,paths,commands,text,width,error]) {
  const bytes=Buffer.from(error || '')
  const room=ptr+8*(paths.length+commands.length)+Buffer.byteLength(text)+Buffer.byteLength(id)+width+bytes.length+140-api.memory.buffer.byteLength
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


  const p=input(Buffer.from(id)), q=input(paths,true), r=input(commands,true), t=input(Buffer.from(text))
  const work=cursor, out=work+16+8*Math.ceil(width/8)
  b.writeUInt32LE(work+8,work)
  b.writeUInt32LE(out+8,out)
  b.fill(33,work+8,work+width+9)
  b.fill(33,out+8,out+bytes.length+9)
  function call(n,size){
    b.writeUInt32LE(n,work+4)
    b.writeUInt32LE(size,out+4)
    assert.equal(api.laser_lo_units_timing_inputs(p,q,r,t,work,out,ptr),0)
    return b.readBigUInt64LE(ptr)
  }
  if(width) assert.equal(call(width-1,bytes.length),0xffffffffffffffffn)
  if(bytes.length) assert.equal(call(width,bytes.length-1),BigInt(bytes.length))
  assert(b.subarray(out+8,out+bytes.length+9).every(x=>x===33))
  assert.equal(call(width,bytes.length),BigInt(bytes.length),JSON.stringify([id,paths,commands,text,error]))
  assert.deepEqual(b.subarray(out+8,out+bytes.length+8),bytes)
  assert.equal(b[out+8+bytes.length],33)
  assert.equal(b[work+8+width],33)
}
// A same-width miss in a middle component cannot name a timing file.
for(const word of ['loop/tAbles/recorded.jsonl','lOop/tables/recorded.jsonl']) {
  check(['typo',[word.length],[],word,0,null])
}
const escaped='"loop/tables/recorded.jsonl\\_"'
check(['escape',[],[escaped.length],escaped,escaped.length,
       'escape: name loop/tables/recorded.jsonl exactly in paths'])
let count=0
for(const file of process.argv.slice(3)) {
  for(const line of fs.readFileSync(file,'utf8').split('\n').filter(Boolean)) {
    check(JSON.parse(line))
    count++
  }
}
assert(count>0)
console.log(count)
