import { strict as assert } from 'node:assert'
import { readFileSync } from 'node:fs'

const mod = new WebAssembly.Module(readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const { memory, __heap_base, laser_la_measure_batch } = new WebAssembly.Instance(mod).exports
const bytes = readFileSync(process.argv[3])
const count = (bytes.length - 8) / 48
assert(Number.isInteger(count) && count > 0)
const args = __heap_base.value
const base = args + 16
const extra = base + count * 40 - memory.buffer.byteLength
if (extra > 0) memory.grow(Math.ceil(extra / 65536))
const data = new DataView(memory.buffer)
new Uint8Array(memory.buffer, base, count * 40).set(bytes.subarray(0, count * 40))
function check(start, length, answer) {
  data.setUint32(args, base + start * 40, true)
  data.setUint32(args + 4, length, true)
  assert.equal(laser_la_measure_batch(args, args + 8), 0)
  assert.equal(data.getBigUint64(args + 8, true), bytes.readBigUInt64LE(count * 40 + answer * 8))
}
for (let i = 0; i < count; ++i) check(i, 1, i)
check(0, count, count)
console.log(count, 'Wasm host rows and one full batch matched Rust')
