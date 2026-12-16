const fs=require('node:fs'), assert=require('node:assert/strict')
const m=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('scope.wasm'))).exports
const base=m.memory.grow(2)*65536, mem=Buffer.from(m.memory.buffer)
function slice(i,n) {
  const at=base+8*i
  mem.writeUInt32LE(base+4096*(1+i),at)
  mem.writeUInt32LE(n,at+4)
  return at
}
function run([rows,cells,ranges,edges,y],invalid=false){
  const args=[rows,cells,ranges,edges].map((v,i)=>{
    const off=base+4096*(i+1)
    v.forEach((n,j)=>{
      if(i==1)mem.writeBigUInt64LE(BigInt(n),off+8*j)
      else mem.writeUInt32LE(n,off+4*j)
    })
    return slice(i,v.length)
  })
  for(let len=0;len<=y.length+1;len++){
    mem.fill(0xab,base+20480,base+24576)
    assert.equal(m.laser_cp_scope(...args,slice(4,len),base+64),0)
    assert.equal(mem.readUInt32LE(base+64),invalid?0xfffffffe:len<y.length?0xffffffff:y.length)
    if(len>=y.length)y.forEach((n,j)=>assert.equal(mem.readUInt32LE(base+20480+4*j),n))
  }
}
for(const s of fs.readFileSync(process.argv[2],'utf8').trim().split('\n'))run(JSON.parse(s))
for(const p of [[],[58],[58,0,0,0,0],[80,0,0,0]])run([p,[],[],[],[]],true)
