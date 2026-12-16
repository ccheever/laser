const fs=require('node:fs'), assert=require('node:assert/strict')
const m=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('projection.wasm'))).exports
const base=m.memory.grow(16)*65536, mem=Buffer.from(m.memory.buffer)
const none=0xffffffff,bad=none-1
function slice(i,n){
  const at=base+8*i
  mem.writeUInt32LE(base+65536*(1+i),at)
  mem.writeUInt32LE(n,at+4)
  return at
}
const result=base+64
function run(status){
  assert.equal(status,0)
  return mem.readUInt32LE(result)
}
let count=0
for(const line of fs.readFileSync(process.argv[2],'utf8').trim().split('\n')){
  const [mode,p,cells,ranges,edges,text,y]=line.split(':')
  const args=[p,cells,ranges,edges].map((s,i)=>{
    const ns=s?s.split(','):[]
    ns.forEach((n,j)=>{
      const off=base+65536*(i+1)
      if(i===1) mem.writeBigUInt64LE(BigInt(n),off+8*j)
      else mem.writeUInt32LE(+n,off+4*j)
    })
    return slice(i,ns.length)
  })
  Buffer.from(text,'hex').copy(mem,base+5*65536)
  function project(n){
    return run(m.laser_cp_project(+mode,...args,slice(4,text.length/2),slice(5,1024),slice(6,n),result))
  }
  if(y.length) assert.equal(project(y.length/2-1),none,line)
  const n=project(y.length/2)
  assert.equal(n,y.length/2,line)
  assert.equal(mem.subarray(base+7*65536,base+7*65536+n).toString('hex'),y,line)
  count++
}
for (const [mode,n,c] of [[5,4,0],[0,3,0],[2,5,0],[4,0,0],[3,0,2]])
  assert.equal(run(m.laser_cp_project(mode,slice(0,n),slice(1,c),slice(2,0),slice(3,0),slice(4,0),slice(5,8),slice(6,8),result)),bad)
const start=base+65536, ids=new Map()
mem.fill(0,start,start+65536)
const intern=(a,len)=>run(m.laser_cp_intern(...a,slice(0,len),result))
let len=12
assert.equal(intern([1,2,3,4],11),none)
for(const a of [[1,2,3,4],[1,2,3,4],[1,2,3,5],[1,2,4,4],[1,3,3,4],[2,2,3,4],[none,none,none,none],
                 ...Array.from({length:512},(_,i)=>[i,i*7,0,0])]){
  if(!ids.has(String(a))) ids.set(String(a),ids.size)
  let id=intern(a,len)
  if(id===none){
    assert.equal(ids.size,Math.floor((len-2)/10)+1)
    len*=2
    id=intern(a,len)
  }
  assert.equal(id,ids.get(String(a)))
  for(const [key,expect] of ids) assert.equal(intern(key.split(',').map(Number),len),expect)
}
console.log(count,ids.size)
