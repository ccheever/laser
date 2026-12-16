// Exercise mutable record loans directly. Test functions cannot construct
// writable slices of imported records. Keep a separate ordered reference.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const base = k.memory.grow(1)*65536, result = base+16, rows = base+64
const v = new DataView(k.memory.buffer)
let model = [], calls = 0
function loan(n) {
  v.setUint32(base,rows,true)
  v.setUint32(base+4,n,true)
}
function check() {
  model.forEach((row,i) => {
    const p = rows+i*40
    const got = [0,8,16].map(j=>v.getBigUint64(p+j,true))
    got.push(v.getFloat64(p+24,true),v.getFloat64(p+32,true))
    assert.deepEqual(got,row)
  })
  calls++
}
function put(key,seq,lo,hi,n=model.length+1,count=model.length) {
  loan(n)
  const row=[key,~key & max,seq,lo,hi]
  const i=model.findIndex(x=>x[0]===key)
  const at=model.filter(x=>x[0]<key).length
  let rc=-1
  if(count<=n && i>=0) { model[i]=row; rc=-2-i }
  else if(count<n) { model.splice(at,0,row); rc=at }
  assert.equal(k.laser_ai_table_put(base,count,...row,result),0)
  assert.equal(v.getBigInt64(result,true),BigInt(rc))
  check()
}
function lookup(key,remove=false) {
  loan(model.length)
  const at=model.findIndex(x=>x[0]===key)
  const f=remove?k.laser_ai_table_remove:k.laser_ai_table_get
  assert.equal(f(base,key,result),0)
  assert.equal(v.getBigInt64(result,true),BigInt(at))
  if(remove && at>=0) model.splice(at,1)
  check()
}
function ack(through) {
  loan(model.length)
  model=model.filter(x=>x[2]>through)
  assert.equal(k.laser_ai_pending_edits(base,through,result),0)
  assert.equal(v.getUint32(result,true),model.length)
  check()
}
const max=(1n<<64n)-1n
const floats=[-0,0,Infinity,-Infinity,NaN,Number.MIN_VALUE,-23.5]
lookup(1n); lookup(0n,true); ack(0n)
put(0n,1n,0,0,0)
for (const [i,key] of [max,0n,4n,6n,2n,max-1n,12n].entries())
  put(key,BigInt(i),floats[i],floats[6-i])
put(3n,0n,0,0,7)
put(2n,0n,0,0,7,8)
for(const key of [0n,1n,2n,4n,5n,6n,8n,12n,max-1n,max]) lookup(key)
put(4n,max,-0,Infinity,7)
put(0n,7n,NaN,Number.MIN_VALUE)
put(max,2n,0,-0)
for(const key of [1n,0n,max,12n,12n]) lookup(key,true)
ack(2n); ack(3n); ack(5n); ack(max)
put(1n,0n,1,1); lookup(2n,true); lookup(1n,true)
console.log(calls,'record operations')
