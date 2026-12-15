// Exercise adapter retries against Rust answers. A smaller loan can
// request a retry. Any success must already return every expected byte.
const fs=require("node:fs"),assert=require("node:assert/strict")
const cases=fs.readFileSync(process.argv[4]||"vectors","utf8").trim().split("\n").map(s=>{
  const [op,x,y]=s.split(":")
  return [+op,Buffer.from(x,"hex"),Buffer.from(y,"hex")]
})
function bounds(m,seed,record){
  const base=m.memory.grow(256)*65536, mem=Buffer.from(m.memory.buffer)
  function slice(off,p,n){
    mem.writeUInt32LE(base+p,base+off)
    mem.writeUInt32LE(n,base+off+4)
    return base+off
  }
  function run(op,len,w,d){
    const status=(m.laser_ca_run||m.laser_ca_replay)(op+seed*1000,slice(0,64,len),slice(8,4000000,w),slice(16,12000000,d),base+24)
    assert.equal(status,0)
    return mem.readUInt32LE(base+24)
  }
  const full=0xffffffff
  record("width")
  assert.equal(run(0,0,0,0xfffffffd),full-2)
  record("unsupported")
  let empty=Buffer.alloc(26)
  empty[1]=255
  empty[6]=26
  empty.copy(mem,base+64)
  assert.equal(run(24,26,25,0),full)
  assert.equal(run(24,26,26,0),full-1)
  record("malformed")
  for(const [length,index,value] of [[26,0,1],[26,2,2],[26,6,25],[27,6,27],[26,18,2],[51,27,2],[51,32,50],[51,32,52]]){
    let bad=Buffer.alloc(length)
    empty.copy(bad)
    bad[6]=length
    if(length===51){bad[26]=1;bad[27]=1;bad[32]=51}
    bad[index]=value
    bad.copy(mem,base+64)
    assert.equal(run(0,length,0,0),full-1)
  }
  record("wire bytes")
  for(let b=0;b<256;b++){
    const raw=Buffer.alloc(27)
    raw[1]=b
    raw[6]=27
    raw[18]=1
    raw[26]=b
    raw.copy(mem,base+64)
    // One-byte UTF-8 permits only ASCII. Unknown root tags are opaque.
    assert.equal(run(0,27,0,0),b<128?0:full-1)
  }
  let i=0
  for(const [op,x,y] of cases){
    record(i++)
    if(op===10)continue // prepass returns a boolean in the count
    x.copy(mem,base+64)
    const limit=x.length*2+(op===22?16384:0)
    for(const [w,d] of [[x.length,Math.max(y.length,512)],[limit,y.length],[limit,Math.max(0,y.length-1)]]){
      mem.fill(0,base+4000000,base+4000000+w*4)
      mem.fill(0xa5,base+12000000,base+12000000+d)
      const n=run(op,x.length,w,d)
      if(n===full)continue
      assert.equal(n,y.length)
      assert(n<=d)
      assert(mem.subarray(base+12000000,base+12000000+n).equals(y))
    }
  }
}
if(require.main===module){
  let name
  try{
    bounds(new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[3]||"ca.wasm"))).exports,+process.argv[2]||0,i=>name=i)
  }catch(e){console.error("capacity check",name);throw e}
  console.log(cases.length,"capacity checks passed")
}
module.exports=bounds
