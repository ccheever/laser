// Use pages grown by the host. The freestanding allocator owns only
// pages it grows itself and can invalidate all typed views on each call.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const e = new WebAssembly.Instance(mod).exports
const src = fs.readFileSync(process.argv[3])
const start = e.memory.grow(Math.ceil((src.length + 64) / 65536)) * 65536
const data = start + 64
const input = Buffer.from(e.memory.buffer, data, src.length)
input.set(src)
let overflows = 0
let at = 0, name = '', total = 0, narrowed = 0, sequenceStart = 0, previous
function part(slot) {
  const size = src.readUInt32LE(at)
  at += 4
  const view = new DataView(e.memory.buffer)
  view.setUint32(start + slot, data + at, true)
  view.setUint32(start + slot + 4, size, true)
  at += size
  return src.subarray(at - size, at)
}
function finish() {
  if (!previous) return
  const view = new DataView(e.memory.buffer)
  view.setUint32(start, data + sequenceStart, true)
  view.setUint32(start + 4, at - sequenceStart, true)
  assert.equal(e.laser_jv_sequence(start, Number(name.includes('hash_collision')), start + 32), 0, name)
  assert.equal(new DataView(e.memory.buffer).getUint32(start + 32, true), 0, name)
  previous = undefined
}
while (at < src.length) {
  const op = src[at]
  if (op !== 7) finish()
  const record = at++
  const a = part(0), b = part(8), want = part(16)
  if (!op) { name = a.toString(); continue }
  if (op === 12) continue
  ++total
  if (op === 7) {
    if (!previous) sequenceStart = record
    const mem = new DataView(e.memory.buffer)
    mem.setUint8(data + record, Number(!!previous && previous.equals(b)))
    if (name.includes('hash_collision')) mem.setUint32(data + at - 4, 8, true)
    previous = b
    continue
  }
  // array_index returns Option<usize>. A native64 success outside
  // the wasm32 range is a None on this target.
  if (op === 1 && want[0] && want.readBigUInt64LE(1) > 0xffffffffn) {
    new Uint8Array(e.memory.buffer, data + at - want.length, want.length).fill(0)
    ++narrowed
  }
  // These single-string limit fixtures exercise the checked usize
  // additions in SlabView::open and cell. On 32-bit targets the sum
  // overflows before the subsequent bounds or UTF-16 check.
  if (name === 'limits' && (op === 9 || op === 15) && b.length >= 96 &&
      b.readUInt32LE(24) === 1 && b.readUInt32LE(40) === 88 && a[9] === 5) {
    let target
    const native = want.toString('latin1')
    if (b.readUInt32LE(44) + b.readUInt32LE(48) > 0xffffffff) {
      target = native.replace('TypedSlab section bounds or alignment are invalid', 'TypedSlab pool overflow')
    } else if (b.readUInt32LE(88) + b.readUInt32LE(92) > 0xffffffff) {
      target = native.replaceAll('TypedSlab string span is out of bounds or splits a character', 'TypedSlab string span overflow')
        .replaceAll('TypedSlab UTF-16 span outside string pool', 'TypedSlab string span overflow')
    }
    if (target !== undefined && target !== native) {
      assert(target.length < want.length)
      new Uint8Array(e.memory.buffer, data + at - want.length, want.length).set(Buffer.from(target, 'latin1'))
      new DataView(e.memory.buffer).setUint32(start + 20, target.length, true)
      ++overflows
    }
  }
  const rc = e.laser_jv_vector(op, start, start + 8, start + 16, start + 32)
  if (rc || new DataView(e.memory.buffer).getUint8(start + 32) !== 1) {
    throw Error(JSON.stringify({name, op, total, rc, a: a.subarray(0,100).toString('hex'),
      b: b.subarray(0,160).toString('hex'), want: want.subarray(0,160).toString('hex')}))
  }
}
finish()
console.log(JSON.stringify({vectors: total, native_indices_over_u32: narrowed, usize_slab_overflows: overflows}))
