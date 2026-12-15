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
const bytes = {}
for (const [,name,hex] of readFileSync(process.env.AR_DIR + '/oracle/small.lsrk','utf8').matchAll(/GC_AR_TEST_(\w+): Slice\[u8\]=b"([^"]*)"/g)) {
  bytes[name] = Buffer.from(hex.replaceAll('\\x',''), 'hex')
}
let free = pos+256
let next = pos
function slice(count, stride, input) {
  const descriptor = next
  next += 8
  v.setUint32(descriptor,free,true)
  v.setUint32(descriptor+4,count,true)
  if (input) new Uint8Array(v.buffer,free,count).set(input)
  free += (count*stride+7)&~7
  return descriptor
}
const result = pos+128
const root = slice(bytes.ROOT.length,1,bytes.ROOT)
const index = slice(128,4)
const refs = slice(128,4)
const live = slice(128,8)
const nodes = slice(512,8)
assert.equal(k.laser_gc_archives_decode(root,index,refs,live,nodes,result),0)
assert.equal(v.getUint32(result,true),0)
const at = v.getUint32(index,true)
assert.equal(v.getUint32(at,true),83)
assert.equal(v.getUint32(at+4,true),4)
assert.equal(v.getUint32(at+8,true),2)
// Corrupt a single byte without resealing.
v.setUint8(v.getUint32(root,true)+16,0)
assert.equal(k.laser_gc_archives_decode(root,index,refs,live,nodes,result),0)
assert.equal(v.getUint32(result,true),3)
const work = slice(4096,1)
const dst = slice(4096,1)
for (const [input,expected] of [[bytes.SAVE,bytes.COMPACT],[bytes.EXPECTED,bytes.EXPECTED]]) {
  const src = slice(input.length,1,input)
  assert.equal(k.laser_gc_compact_save(src,nodes,index,work,dst,result),0)
  assert.equal(v.getUint32(result+4,true),0)
  assert.equal(v.getUint32(result+48,true),expected.length)
  assert.deepEqual(Buffer.from(v.buffer,v.getUint32(dst,true),expected.length),expected)
}
console.log('wasm32 root decode, digest refusal and save compaction passed')
