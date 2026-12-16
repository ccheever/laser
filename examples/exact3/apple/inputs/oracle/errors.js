const verdicts=["Accepted", "Queued", "Idle", "Delayed", "Dropped", "WrongSession", "StaleGeneration", "Suspended", "OwnerGone", "OwnerPaused", "OwnerInactive", "UnknownCapability", "Consumed", "OutOfOrder", "Cancelled", "CommitRefused", "AppRefused", "Ended", "NotEnded", "InvalidOwner", "QueueFull", "ReplyRefused"]
const messages=[
  "{}",
  "turn {}; inspect the engine record",
  "wake {}; inspect the clock input and queue",
  "post shown {}; check the displayed target and queue",
  "live clock {}; select a live clock when building the session",
  "live clock {}; lend the clock after the session opens",
  "worker turn {}",
  "worker scroll {}",
  "response delivery refused: {}",
  "text scale refused ({})",
  "window page refused ({})",
  "viewport update refused ({})"
]
const assert=require('node:assert/strict')
const k=new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync(process.argv[2]))).exports
const base=k.memory.grow(1)*65536,v=new DataView(k.memory.buffer),bytes=new Uint8Array(k.memory.buffer,base+64,128)
let calls=0
function test(tag,id,cap,expected){
  v.setUint32(base,base+64,true)
  v.setUint32(base+4,cap,true)
  bytes.fill(0xab)
  assert.equal(k.laser_ai_diagnostic(base,tag,id,base+16),0)
  const full=Buffer.alloc(128,0xab)
  if(typeof expected==='string') full.write(expected)
  assert.equal(v.getBigInt64(base+16,true),BigInt(typeof expected==='string'?expected.length:expected))
  assert.deepEqual(Buffer.from(bytes),full)
  calls++
}
messages.forEach((m,i)=>verdicts.forEach((v,j)=>{
  const text=m.replace('{}',v)
  for(const n of [0,1,text.length-1,text.length,128]) test(i,j,n,n<text.length?-1:text)
}))
test(0,verdicts.length,128,-2)
test(messages.length,0,128,-2)
console.log(calls,'diagnostics')
