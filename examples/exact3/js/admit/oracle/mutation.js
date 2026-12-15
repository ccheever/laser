const fs = require('node:fs')
const vectors = fs.readFileSync('vectors.bin')
const moduleBytes = fs.readFileSync(process.argv[2])
const e = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const base = e.__heap_base.value
e.memory.grow(64)
const mem = Buffer.from(e.memory.buffer)
function slice(offset, ptr, len) {
  mem.writeUInt32LE(ptr, base + offset)
  mem.writeUInt32LE(len, base + offset + 4)
  return base + offset
}
let count = 0
for (let pos = 0; pos < vectors.length;) {
  const o = vectors[pos], g = vectors[pos+1], w = vectors[pos+2]
  const n = vectors.readUInt32LE(pos+3), size = vectors.readUInt32LE(pos+7)
  const src = base + 48
  const t = (src + n + 3) & ~3
  const words = n * 18 + 36
  const buf = t + words * 4
  const dst = buf + n
  pos += 11
  vectors.copy(mem,src,pos,pos+n)
  pos += n
  const run = w ? e.laser_ja_admit_and_rewrite_traps : e.laser_ja_admit_source
  const status = run(slice(0,src,n),o,g,slice(8,t,words),slice(16,buf,n),slice(24,dst,4096),base+32)
  const len = mem.readUInt32LE(base+32)
  if (status || len!==size || !mem.subarray(dst,dst+len).equals(vectors.subarray(pos,pos+size))) {
    console.log('refused by vector',count,'status',status,'length',len,'expected',size)
    process.exit(7)
  }
  pos += size
  count++
}
if (count!==592) throw Error('unexpected packet count')
console.log(count,'vectors matched')
