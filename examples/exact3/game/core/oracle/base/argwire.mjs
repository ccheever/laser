import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync('shared/argwire.wasm'))
const k = instance.exports
const addr = k.memory.grow(1) * 65536
const memory = new DataView(k.memory.buffer, addr)
const counts = [0, 0, 0]
const input = new Uint8Array(k.memory.buffer, addr + 64, 12)
const answer = new Uint8Array(k.memory.buffer, addr + 80, 64)
const info = new Uint32Array(k.memory.buffer, addr + 144, 3)
memory.setUint32(0, addr + 64, true)
memory.setUint32(8, addr + 80, true)
memory.setUint32(12, 64, true)
memory.setUint32(16, addr + 144, true)
memory.setUint32(20, 3, true)
let n = 0
let rest = Buffer.alloc(0)
for await (const chunk of process.stdin) {
  const block = Buffer.concat([rest, chunk])
  let i = 0
  for (; i + 96 <= block.length; i += 96) {
    const tag = block[i]
    const len = block[i + 1]
    memory.setUint32(4, len, true)
    input.set(block.subarray(i + 16, i + 16 + len))
    answer.fill(0xff)
    info.fill(0xffffffff)
    const result = k.laser_gc_wire_trace(tag, addr, addr + 8, addr + 16, addr + 24)
    const size = block[i + 4]
    const expected = block.subarray(i + 32, i + 32 + size)
    if (result !== 0 || info[0] !== block[i + 2] || info[1] !== block[i + 3] ||
        info[2] !== size || memory.getBigUint64(24, true) !== block.readBigUInt64LE(i + 8) ||
        !expected.equals(answer.subarray(0, size))) {
      throw new Error('Mismatch at ' + n + ' tag ' + tag + ' input ' + input.slice(0, len) +
        ' expected ' + [...block.subarray(i, i + 96)] + ' got ' + info + ' answer ' + answer)
    }
    counts[info[0]]++
    n++
  }
  rest = block.subarray(i)
}
assert.equal(rest.length, 0)
assert.ok(n >= 1000000 && counts.every(c => c > 0))
console.log('Wasm accepted', counts[0], 'ended', counts[1], 'invalid', counts[2])
