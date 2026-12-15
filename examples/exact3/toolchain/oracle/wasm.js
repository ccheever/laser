const fs = require('node:fs')
const m = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('xtc.wasm'))).exports
m.memory.grow(4)
const base = m.__heap_base.value
const mem = Buffer.from(m.memory.buffer)
function slice(at, p, len) {
  mem.writeUInt32LE(p, at)
  mem.writeUInt32LE(len, at+4)
  return at
}
const vectors = fs.readFileSync('vectors.jsonl', 'utf8').trimEnd().split('\n')
for (const [i, line] of vectors.entries()) {
  const [kind, path, hex, error] = JSON.parse(line)
  const a = Buffer.from(hex, 'hex'), b = Buffer.from(path)
  const want = Buffer.from(error ? error[1]+error[2] : '')
  const p = base+64, q = p+a.length, d = q+b.length
  if (d+want.length+1>mem.length) throw Error('fixture memory')
  a.copy(mem,p)
  b.copy(mem,q)
  mem.fill(0xab,d,d+want.length+1)
  const status=m.laser_xtc_check(kind,slice(base,p,a.length),slice(base+8,q,b.length),
    slice(base+16,d,want.length),base+24)
  if (status || mem.readUInt32LE(base+24)!==(error?Buffer.byteLength(error[1]):0) ||
      mem.readUInt32LE(base+28)!==(error?Buffer.byteLength(error[2]):0) ||
      !mem.subarray(d,d+want.length).equals(want) || mem[d+want.length]!==0xab)
    throw Error('wrong result at '+i+' status '+status)
}
console.log(vectors.length+' wasm comparisons')
