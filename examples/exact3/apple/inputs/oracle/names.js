const assert = require('node:assert/strict')
const k = new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync(process.argv[2]))).exports
const p=k.memory.grow(1)*65536, v=new DataView(k.memory.buffer), bytes=new Uint8Array(k.memory.buffer)
const out=p+48
let calls=0
function loan(i,n) {
  v.setUint32(p+8*i,p+128+256*i,true)
  v.setUint32(p+8*i+4,n,true)
  return p+128+256*i
}
function store(i,n,used,slot,id,text,space=n+1,capacity=used+Buffer.byteLength(text)) {
  const name=Buffer.from(text), src=loan(4,name.length)
  const r=loan(i,space), t=loan(i+2,capacity)
  bytes.set(name,src)
  const before=bytes.slice(r,r+768)
  const ok=n<space && used+name.length<=capacity
  assert.equal(k.laser_ai_store_name(p+i*8,p+(i+2)*8,n,used,slot,id,p+32,out),0)
  assert.equal(v.getUint8(out),+ok)
  if(ok){
    const values=[slot,id,used,name.length,0]
    values.forEach((x,j)=>new DataView(before.buffer).setUint32(n*20+j*4,x,true))
    before.set(name,512+used)
  }
  assert.deepEqual(bytes.slice(r,r+768),before)
  calls++
}
function project(code,same=true) {
  assert.equal(k.laser_ai_project_names(p,p+8,p+16,p+24,+same,out),0)
  assert.equal(v.getUint32(out,true),code)
  calls++
}
for(let i=0;i<4;i++) loan(i,0)
project(3); project(4,false)
store(0,0,0,7,4,'α'); project(0)
store(1,0,0,7,4,'α'); project(3)
store(1,1,2,0,5,''); project(1)
store(0,1,2,0,5,''); project(4,false)
store(0,2,2,1,2,'xy'); project(2)
for(const [slot,id,s] of [[2,2,'xy'],[1,1,'xy'],[1,2,'x'],[1,2,'xz'],[1,2,'zy'],[1,2,'xy']]){
  store(1,2,2,slot,id,s)
  project(s==='xy' && slot===1 && id===2 ? 3 : 1)
}
for(const i of [2,3]) {
  loan(i,0);project(1)
  loan(i,3);project(1)
  loan(i,4);project(3)
}
store(0,3,4,1,6,'z',3)
store(0,4,4,1,6,'z',3)
store(0,3,4,1,6,'',4,3)
store(0,3,4,1,6,'x',4,4)
store(0,3,4,1,6,'xy',5,8)
console.log(calls,'name operations')
