const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(mod).length,0)
const k = new WebAssembly.Instance(mod).exports
const p = k.memory.grow(1)*65536
const b = Buffer.from(k.memory.buffer)
let count=0
for (const line of fs.readFileSync(process.argv[3],'utf8').trim().split('\n')) {
  const [kind,s,n,m] = JSON.parse(line)
  if (!['scrub','pid','tail','reason'].includes(kind)) continue
  const bytes = Buffer.from(s)
  assert.ok(bytes.length<65500)
  b.writeUInt32LE(p+16,p)
  b.writeUInt32LE(bytes.length,p+4)
  bytes.copy(b,p+16)
  const args = kind==='tail'?[p,BigInt(n),p+8]:[p,p+8]
  const fn = k['laser_lo_process_'+(kind==='scrub'?'scrubbed':kind)]
  assert.equal(fn(...args),0,line)
  const result = kind==='scrub'?b[p+8]:b.readUInt32LE(p+8)
  assert.equal(result,Number(kind==='tail'?m:n),line)
  count++
}
assert.ok(count>=265)
console.log(count)
