const fs = require("node:fs")
const assert = require("node:assert/strict")
const m = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(m).length, 0)
const k = new WebAssembly.Instance(m).exports
const heap = k.memory.grow(8)*65536
const mem = Buffer.from(k.memory.buffer)
let pos = heap
function alloc(n) {
  const at = pos
  pos += Math.ceil(n/8)*8
  assert.ok(pos<=mem.length)
  return at
}
function slice(input) {
  const bytes = Buffer.from(input)
  const desc = alloc(8), p = alloc(bytes.length)
  bytes.copy(mem,p)
  mem.writeUInt32LE(p,desc)
  mem.writeUInt32LE(bytes.length,desc+4)
  return desc
}
function call(name,...args) {
  const ret=alloc(8)
  mem.fill(0,ret,ret+8)
  assert.equal(k["laser_lo_defects_"+name](...args,ret),0)
  return mem.readBigUInt64LE(ret)
}
const lines=name=>fs.readFileSync("oracle/"+name+".jsonl","utf8").trimEnd().split("\n").map(JSON.parse)
let count=0
for(const [unit,seed,expect,r,active,msg,prefix] of lines("rows")) {
  pos=heap
  const tag=r===null ? -1 : 0
  assert.equal(call("active",tag),BigInt(active))
  assert.equal(call("misshapen",slice(unit),slice(seed),slice(expect),tag,slice(r||"")),msg===null?0n:msg.startsWith("active")?1n:2n)
  const n=Buffer.byteLength(prefix)
  const dst=slice(Buffer.alloc(n))
  assert.equal(call("prefix",slice(seed),dst),BigInt(n))
  const p=mem.readUInt32LE(dst)
  assert.equal(mem.toString("utf8",p,p+n),prefix)
  count++
}
for(const [tag,data,prefix,expect,line] of lines("calls")) {
  if(tag!=="witness")continue
  pos=heap
  const span=call("witness",slice(data),slice(prefix),slice(expect))
  if(line===null)assert.equal(span,0xffffffffffffffffn)
  else {
    const start=Number(span>>32n)
    assert.equal(Buffer.from(data).toString("utf8",start,start+Number(span&0xffffffffn)),line)
  }
  count++
}
function loan(n, stride) {
  const descriptor = alloc(8), p = alloc(n*stride)
  mem.writeUInt32LE(p,descriptor)
  mem.writeUInt32LE(n,descriptor+4)
  return descriptor
}
pos=heap
const table=fs.readFileSync(process.env.RUST_TREE+"/defects/defects.toml")
const decoded=loan(65536,1), fields=loan(4096,8)
const result=call("decode",slice(table),loan(32768,4),loan(65536,1),loan(16384,4),decoded,fields)
const num=Number(result)-1
const reference=lines("calls").filter(([kind,rows])=>kind==="shape" && rows.length===num)
const start=mem.readUInt32LE(decoded)
const records=Array.from({length:num},(_,i)=>Array.from({length:7},(_,f)=>{
  const w=mem.readBigUInt64LE(mem.readUInt32LE(fields)+(7*i+f)*8)
  if (w===0xffffffffffffffffn) return null
  const p=start+Number(w>>32n)
  return mem.toString("utf8",p,p+Number(w&0xffffffffn))
}))
assert.ok(reference.some(([,rows])=>JSON.stringify(records)===JSON.stringify(rows)))
assert.ok(num>0)
count+=num
const none=0xffffffffffffffffn
function words64(xs) {
  const b=Buffer.alloc(xs.length*8)
  xs.forEach((v,i)=>b.writeBigUInt64LE(Number.isSafeInteger(v)?BigInt(v):none,8*i))
  const d=slice(b)
  mem.writeUInt32LE(xs.length,d+4)
  return d
}
function read64(a,i) { return mem.readBigUInt64LE(mem.readUInt32LE(a)+8*i) }
function bytesAt(a,n) {
  const start=mem.readUInt32LE(a)
  return mem.subarray(start,start+Number(n))
}
for(const [phase,flags,code,unavailable,log,data,cleanup,row,text,header,payload,tag,error,record] of lines("execution")) {
  pos=heap
  const words=loan(5,8), saved=loan(16384,1), check=slice(data)
  const n=call("capture",phase,flags,code,unavailable,slice(log),check,slice(cleanup),words,saved)
  assert.deepEqual(bytesAt(saved,n),Buffer.from(payload))
  header.forEach((v,i)=>assert.equal(read64(words,i),Number.isSafeInteger(v)?BigInt(v):none))
  mem.writeUInt32LE(Number(n),saved+4)
  const answer=loan(5,8),reason=loan(16384,1),out=loan(32768,1)
  assert.equal(call("emit",1,words64(row),slice(text),slice("rev"),slice("tree"),words,saved,check,
                    answer,loan(16384,1),reason,out),0n)
  assert.equal(read64(answer,3),BigInt(tag))
  assert.equal(read64(answer,4),read64(words,2))
  assert.deepEqual(bytesAt(reason,read64(answer,1)),Buffer.from(error||""))
  assert.deepEqual(bytesAt(out,read64(answer,2)),Buffer.from(record))
  count++
}
console.log(count)
