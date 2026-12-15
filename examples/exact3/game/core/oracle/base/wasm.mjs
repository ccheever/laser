import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync('gc.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(1)
const view = new DataView(k.memory.buffer)
const rows = readFileSync('reference.txt', 'utf8').trimEnd().split('\n')
for (const row of rows) {
  const [op, ...args] = row.split(' ')
  if (op === 'i') {
    assert.equal(k.laser_gc_chance_id(ret), 0)
    assert.equal(view.getBigUint64(ret, true), BigInt(args[0]))
    continue
  }
  if (op === 'a') {
    const [seed, tick, index, selector, kind, value, name, purpose, tag, word, expected] = args
    slice(ret + 32, ret + 64, Buffer.from(name, 'hex'))
    slice(ret + 40, ret + 128, Buffer.from(purpose, 'hex'))
    assert.equal(k.laser_gc_draw(BigInt(seed), BigInt(tick), Number(index), Number(selector),
      BigInt(kind), BigInt(value), ret + 32, ret + 40, ret), 0)
    assert.equal(view.getUint32(ret + 24, true), 0)
    assert.equal(view.getBigUint64(ret, true), BigInt(tag))
    assert.equal(view.getBigUint64(ret + 8, true), BigInt(word))
    assert.equal(view.getBigUint64(ret + 16, true), BigInt(expected), row)
    continue
  }
  assert.equal(op, 'g')
  const [seed, now, at, index, expected] = args.map(BigInt)
  assert.equal(k.laser_gc_growth(seed, now, at, Number(index), ret), 0)
  assert.equal(view.getBigUint64(ret, true), expected, row)
}
console.log(`matched ${rows.length} additional Rust calls via wasm32`)

function slice(descriptor, base, bytes) {
  view.setUint32(descriptor, base, true)
  view.setUint32(descriptor + 4, bytes.length, true)
  new Uint8Array(k.memory.buffer, base, bytes.length).set(bytes)
}

// Exercise the exact slice ABI, including the fixture larger than one
// fixed array. Compare every output byte and keep guards around the loan.
const binary = readFileSync('vectors.bin')
const srcBase = ret + 128
const dstBase = srcBase + 1100000
k.memory.grow(34)
const mem = Buffer.from(k.memory.buffer)
const desc = (ptr, base, n) => {
  mem.writeUInt32LE(base, ptr)
  mem.writeUInt32LE(n, ptr + 4)
}
let rolls = 0
let blocks = 0
let pos = 0
while (pos < binary.length) {
  const b = binary.subarray(pos)
  if (b[0] === 114) {
    const n = b.readUInt32LE(37)
    const seed = b.readBigUInt64LE(1)
    const kind = b.readBigUInt64LE(9)
    const value = b.readBigUInt64LE(17)
    const tick = b.readBigUInt64LE(25)
    const index = b.readUInt32LE(33)
    desc(ret + 32, srcBase, n)
    b.copy(mem, srcBase, 41, 41 + n)
    assert.equal(k.laser_gc_clock_draw(seed, 0n, tick, kind, value, index,
      1, 1, 0, ret + 32, ret), 0)
    assert.equal(mem.readUInt32LE(ret + 24), 0)
    assert.equal(mem.readBigUInt64LE(ret + 16), b.readBigUInt64LE(41 + n))
    pos += 49 + n
    rolls++
    continue
  }
  assert.ok(b[0] === 99 || b[0] === 100)
  const decode = Number(b[0] === 100)
  const n = b.readUInt32LE(1)
  const expected = b.readUInt32LE(13)
  assert.ok(n <= dstBase - srcBase)
  b.copy(mem, srcBase, 17, 17 + n)
  desc(ret + 32, srcBase, n)
  assert.equal(k.laser_gc_section_capacity(ret + 32, decode, ret), 0)
  const size = mem.readUInt32LE(ret)
  // Malformed inputs with huge advertised lengths need no storage.
  const capacity = b.readUInt32LE(5) === 2 ? 0 : size
  assert.ok(dstBase + capacity + 2 < mem.length)
  desc(ret + 40, dstBase, capacity + 1)
  mem[dstBase] = 123
  mem[dstBase + capacity + 1] = 42
  assert.equal(k.laser_gc_section_append(ret + 32, ret + 40, 1, decode, ret), 0)
  assert.equal(mem.readUInt32LE(ret), b.readUInt32LE(5))
  assert.equal(mem.readUInt32LE(ret + 4), b.readUInt32LE(9))
  assert.equal(mem.readUInt32LE(ret + 8), expected + 1)
  assert.equal(mem[dstBase], 123)
  assert.equal(mem[dstBase + capacity + 1], 42)
  assert.ok(mem.subarray(dstBase + 1, dstBase + 1 + expected)
    .equals(b.subarray(17 + n, 17 + n + expected)))
  pos += 17 + n + expected
  blocks++
}
assert.equal(pos, binary.length)
console.log(`matched ${rolls} rolls and ${blocks} blocks via wasm32`)
