import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync('saves.wasm'))
const k = instance.exports
k.memory.grow(4)
const p = k.__heap_base.value
const v = new DataView(k.memory.buffer)
const bytes = new Uint8Array(k.memory.buffer)
const lines = file => readFileSync(file, 'utf8').trimEnd().split('\n')
const put = (at, x) => v.setUint32(at, x, true)
const get = at => v.getUint32(at, true)
const wide = at => v.getBigUint64(at, true)
function slice(addr, at, n) {
  put(addr, at)
  put(addr+4, n)
}
const source = p+256
slice(p+8, p+16384, 4096)
slice(p+16, p+32768, 8192)
slice(p+24, p+98304, 32768)
const ret = p+64
function input(src) {
  assert.ok(src.length<16000)
  bytes.set(src, source)
  slice(p, source, src.length)
}
const heads = lines('heads.tsv')
for (const row of heads) {
  const [hex, result] = row.split('\t')
  input(Buffer.from(hex, 'hex'))
  assert.equal(k.laser_gc_saves_head(p, ret), 0)
  assert.deepEqual([BigInt(get(ret)), BigInt(get(ret+4)), wide(ret+8), wide(ret+16), BigInt(get(ret+24))], result.split(' ').map(BigInt))
}
const cases = lines('cases.tsv')
function inspect(code, at) {
  assert.equal(k.laser_gc_saves_inspect(p, 0, 1, 0, p+8, p+16, p+24, ret), 0)
  assert.equal(get(ret), code)
  if (code===3 || code===4) assert.equal(get(ret+4), at)
}
for (const row of cases) {
  const [hex, status, result] = row.split('\t')
  input(Buffer.from(hex, 'hex'))
  const meta = Buffer.from(result ?? '', 'hex')
  inspect(Number(status), meta.length>=4 ? meta.readUInt32LE() : 0)
  if (status==='0') {
    assert.equal(wide(ret+24), meta.readBigUInt64LE())
    assert.equal(wide(ret+32), meta.readBigUInt64LE(8))
    assert.equal(get(ret+40), meta.readUInt32LE(16))
    assert.equal(wide(ret+64), meta.readBigUInt64LE(20))
    assert.equal(wide(ret+72), meta.readBigUInt64LE(28))
  }
}
input(Buffer.from(cases[0].split('\t')[0], 'hex'))
const cuts = lines('cuts.tsv')
assert.equal(cuts.length, get(p+4))
for (const [end, expected] of cuts.entries()) {
  put(p+4, end)
  inspect(...expected.split(' ').map(Number))
}
const work = lines('work.tsv')
for (const row of work) {
  const [size, scan, expected] = row.split(' ')
  const n = Number(size)
  const fields = p+16384, nodes = p+98304
  for (let i=0; i<n; i++) put(source+i*4,i)
  slice(p, source, n)
  slice(p+8, fields, n*5)
  slice(p+16, nodes, n*6)
  assert.equal(k.laser_gc_saves_removed(17n,p,0,Number(scan==='true'),p+8,p+16,ret),0)
  assert.equal(get(ret+16),0)
  assert.equal(get(ret+4),n)
  assert.equal(wide(ret+8),BigInt(expected))
  for (let i=0; i<n; i++) {
    const at = fields+i*40
    assert.deepEqual([0,8,16,24,32].map(j=>wide(at+j)),[17n,BigInt(i),0n,0n,1n])
  }
}
console.log(JSON.stringify({heads:heads.length, cases:cases.length, cuts:cuts.length, work:work.length}))
