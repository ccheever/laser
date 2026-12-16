const fs = require("node:fs")
const assert = require("node:assert/strict")
const bytes = fs.readFileSync("loans.bin")
const {memory, laser_cs_normalize_merged: normalize} =
  new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("norm.wasm"))).exports
const heap = memory.grow(1)*65536
const widths = [4,8,4,4,1]
let count=0
for(let offset=0;offset<bytes.length;){
  const n=bytes.readUInt32LE(offset)
  const loan=bytes.subarray(offset+4,offset+4+n)
  offset+=4+n
  const get=i=>loan.readUInt32LE(i*4)
  const dims=Array.from({length:10},(_,i)=>get(i+2))
  const work=10*(dims.reduce((a,b)=>a+b,0)+256)
  const required=heap+n+work*8+dims[7]+512
  if(required>memory.buffer.byteLength) memory.grow(Math.ceil((required-memory.buffer.byteLength)/65536))
  const mem=Buffer.from(memory.buffer)
  let pos=heap+256, desc=heap, start=48
  const args=[dims[0]/4-1],dest=[]
  function reserve(length,width){
    pos=Math.ceil(pos/8)*8
    mem.writeUInt32LE(pos,desc)
    mem.writeUInt32LE(length,desc+4)
    args.push(desc)
    desc+=8
    const base=pos
    pos+=width*length
    return base
  }
  for(let i=0;i<10;i++){
    if(i===5) reserve(work,8)
    if(i===8) reserve(dims[7]/2,1)
    const w=widths[i%5]
    const base=reserve(dims[i],w)
    const end=start+dims[i]*w
    if(i<5) loan.copy(mem,base,start,end)
    else dest.push([base,start,end])
    start=end
  }
  const stats=reserve(8,4)
  const result=heap+192
  assert.equal(normalize(...args,result),0, `trap at case ${count+1}`)
  assert.equal(mem.readUInt32LE(result),Number(get(1)!==0xffffffff),`case ${count+1}`)
  const lengths=[dims[5]/4,dims[6],dims[7]/2,dims[8],dims[9],get(0),get(1)]
  lengths.forEach((v,i)=>assert.equal(mem.readUInt32LE(stats+4*i),v))
  for(const [base,lo,hi] of dest)
    assert(mem.subarray(base,base+hi-lo).equals(loan.subarray(lo,hi)),`case ${count+1} offset ${lo}`)
  count++
}
console.log(count,"Wasm comparisons passed")
