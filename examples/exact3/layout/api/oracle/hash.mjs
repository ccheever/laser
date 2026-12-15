import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const [wasm, input] = process.argv.slice(2)
const { instance } = await WebAssembly.instantiate(readFileSync(wasm))
const { memory, laser_la_hash_seed: seed, laser_la_hash_extend: write,
  laser_la_hash_finish: finish, __heap_base } = instance.exports
const pos = __heap_base.value
memory.grow(2)
const words = new Uint32Array(memory.buffer, pos, 2)
const result = new BigUint64Array(memory.buffer, pos + 8, 1)
const bytes = new Uint8Array(memory.buffer, pos + 16, 65536)
const data = readFileSync(input)
let count = 0
let total = 0
let writes = 0

function extend(value, start, n) {
  words[0] = pos + 16 + start
  words[1] = n
  assert.equal(write(value, pos, pos + 8), 0)
  writes++
  return result[0]
}

function check(value, expected) {
  assert.equal(finish(value, pos + 8), 0)
  assert.equal(result[0], expected)
}

for (let p = 0; p < data.length;) {
  const n = data.readUInt32LE(p)
  const split = data.readUInt32LE(p + 4)
  const initial = data.readBigUInt64LE(p + 8)
  const prefix = data.readBigUInt64LE(p + 16)
  const expected = data.readBigUInt64LE(p + 24)
  p += 32
  assert(split <= n && p + n <= data.length)
  const row = data.subarray(p, p + n)
  bytes.set(row)
  try {
    assert.equal(seed(0, pos + 8), 0)
    assert.equal(result[0], initial)
    const first = extend(result[0], 0, split)
    check(first, prefix)
    const empty = extend(first, split, 0)
    assert.equal(empty, prefix)
    check(extend(empty, split, n - split), expected)
    assert.equal(seed(1, pos + 8), 0)
    assert.equal(result[0], initial)
    check(extend(result[0], 0, n), expected)
  } catch (error) {
    console.error('case', count, 'split', split, 'bytes', row.toString('hex'))
    throw error
  }
  count++
  total += n
  p += n
}
console.log(count, total, writes)
