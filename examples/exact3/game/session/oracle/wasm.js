const fs = require("fs")
const assert = require("assert")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const clock = k.memory.grow(1)*65536, out = clock+64
const view = new DataView(k.memory.buffer)
function call(name,...args) {
  assert.equal(k["laser_gs_clock_"+name](...args,out),0)
  return view.getUint32(out,true)
}
let rows = 0
for(const line of fs.readFileSync(process.argv[3],"utf8").trim().split("\n")) {
  const [op,arg,n,p,seed,hz,rest,period,until] = line.split(",").map(BigInt)
  view.setUint8(clock+31,Number(seed))
  if(op===0n) assert.equal(k.laser_gs_clock_live(Number(hz),arg,clock),0)
  if(op===1n) {
    call("due",clock,arg)
    assert.strictEqual(view.getBigUint64(out,true),n)
    assert.equal(call("phase",clock),p)
  }
  if(op===2n) call("stop",clock)
  if(op===3n) call("suspend",clock)
  if(op===4n) assert.equal(call("rest",clock,Number(arg)),n)
  assert.equal(call("hz",clock),hz)
  assert.equal(call("resting",clock),rest)
  assert.equal(call("period",clock),period)
  assert.equal(call("until_next",clock),until)
  rows++
}
console.log(rows)
