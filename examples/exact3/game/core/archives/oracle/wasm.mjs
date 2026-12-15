import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync('archive.wasm'))
const k = instance.exports
const pos = k.__heap_base.value
k.memory.grow(1)
const v = new DataView(k.memory.buffer)
const cases = readFileSync('prefix.lsrk','utf8').matchAll(/gc_archives_prefix\(b"([^"]*)"\)!=(\d+)/g)
let n = 0
for (const [,s,result] of cases) {
  const b = Buffer.from(s.replaceAll('\\x',''), 'hex')
  v.setUint32(pos,pos+16,true)
  v.setUint32(pos+4,b.length,true)
  new Uint8Array(v.buffer,pos+16,b.length).set(b)
  assert.equal(k.laser_gc_archives_prefix(pos,pos+8),0)
  assert.equal(v.getUint32(pos+8,true),Number(result))
  n++
}
assert(n>0)
console.log(n, 'wasm32 prefixes')
