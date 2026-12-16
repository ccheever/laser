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
console.log(count)
