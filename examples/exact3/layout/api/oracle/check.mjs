import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const [wasm, answers] = process.argv.slice(2)
const { instance } = await WebAssembly.instantiate(readFileSync(wasm))
const { memory, laser_la_probe, __heap_base } = instance.exports
// The generated C ABI passes each two-word slice by address on Wasm32.
const base = __heap_base.value
memory.grow(1)
const buf = new Uint32Array(memory.buffer, base, 136)
buf.set([base + 32, 64, base + 288, 64])
const bytes = readFileSync(answers)
const cases = new Uint32Array(bytes.buffer, bytes.byteOffset, bytes.length / 4)
assert.equal(cases.length % 129, 0)
assert(cases.length > 0)
for (let i = 0; i < cases.length; i += 129) {
  buf.set(cases.subarray(i, i + 64), 8)
  buf[4] = 0xffffffff
  buf.fill(0xdeadbeef, 72)
  assert.equal(laser_la_probe(base, base + 8, base + 16), 0, 'trap at case ' + i / 129)
  assert.equal(buf[4], cases[i + 64], 'length at case ' + i / 129)
  for (let j = 0; j < 64; ++j) {
    if (buf[72 + j] !== cases[i + 65 + j]) {
      assert.fail(`case ${i / 129}, output ${j} expected ${cases[i + 65 + j]} got ${buf[72 + j]}`)
    }
  }
}
console.log('wasm32 matches Rust on', cases.length / 129, 'cases')

if (process.argv[4]) {
  const blob = readFileSync(process.argv[4])
  let total = 0
  for (let p = 0; p < blob.length;) {
    const n = blob.readUInt32LE(p)
    const capacity = 2 + 6 * n
    const input = base + 32 + capacity * 8
    const needed = input + 20 * n - memory.buffer.byteLength
    if (needed > 0) memory.grow(Math.ceil(needed / 65536))
    const args = new Uint32Array(memory.buffer, base, 5)
    args.set([base + 32, capacity, input, 20 * n, 0xffffffff])
    new Uint8Array(memory.buffer, input, 20 * n).set(blob.subarray(p + 4, p + 4 + 20 * n))
    assert.equal(instance.exports.laser_la_mark_replay(base, base + 8, base + 16), 0)
    assert.equal(args[4], 0, 'mark operation after ' + total)
    p += 4 + 20 * n
    total += n
  }
  console.log('wasm32 matches Rust on', total, 'mark operations')
}

if (process.argv[5]) {
  const blob = readFileSync(process.argv[5])
  const indexWords = 81 + 8 * 131072
  const poolWords = 4194304
  const pool = base + 32 + 8 * indexWords
  const data = pool + 8 * poolWords
  let ops = 0
  let tables = 0
  for (let p = 0; p < blob.length;) {
    const n = blob.readUInt32LE(p)
    const needed = data + 40 * n - memory.buffer.byteLength
    if (needed > 0) memory.grow(Math.ceil(needed / 65536))
    const args = new Uint32Array(memory.buffer, base, 7)
    args.set([base + 32, indexWords, pool, poolWords, data, 40 * n, 0xffffffff])
    new Uint8Array(memory.buffer, data, 40 * n).set(blob.subarray(p + 4, p + 4 + 40 * n))
    assert.equal(instance.exports.laser_la_pages_replay(base, base + 8, base + 16, base + 24), 0)
    assert.equal(args[6], 0, 'page table ' + tables)
    p += 4 + 40 * n
    ops += n
    tables++
  }
  console.log('wasm32 matches Rust on', ops, 'operations on', tables, 'page tables')
}

if (process.argv[6]) {
  const blob = readFileSync(process.argv[6])
  const cap = 8192
  const meta = base + 48
  const buckets = meta + 8 * 3 * (cap + 1)
  const keys = buckets + 8 * 4 * cap
  const values = keys + 4 * (cap + 1)
  const input = values + 4 * (cap + 1)
  let ops = 0
  for (let p = 0; p < blob.length;) {
    const n = blob.readUInt32LE(p)
    const needed = input + 32 * n - memory.buffer.byteLength
    if (needed > 0) memory.grow(Math.ceil(needed / 65536))
    const args = new Uint32Array(memory.buffer, base, 11)
    new Uint8Array(memory.buffer, input, 32 * n).set(blob.subarray(p + 4, p + 4 + 32 * n))
    for (const mode of [0, 1]) {
      args.set([meta, 3 * (cap + 1), buckets, 4 * cap, keys, cap + 1,
        values, cap + 1, input, 32 * n, 0xffffffff])
      assert.equal(instance.exports.laser_la_map_stream(
        base, base + 8, base + 16, base + 24, base + 32, mode, base + 40), 0)
      assert.equal(args[10], 0, 'map commands after ' + ops)
    }
    ops += n
    p += 4 + 32 * n
  }
  console.log('wasm32 matches Rust on', ops, 'map and set operations')
}

if (process.argv[7] === '--private') {
  const reply = new Uint32Array(memory.buffer, base, 1)
  reply[0] = 0xffffffff
  assert.equal(instance.exports.laser_la_private_checks(base), 0)
  assert.equal(reply[0], 0, 'private test index')
}
