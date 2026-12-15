import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const [file, vectors] = process.argv.slice(2)
const { instance } = await WebAssembly.instantiate(readFileSync(file))
const { memory, laser_la_leaf_call, laser_la_leaf_contract, __heap_base } = instance.exports
const base = __heap_base.value
memory.grow(1)
const args = new Uint32Array(memory.buffer, base, 8)
const input = new BigUint64Array(memory.buffer, base + 32, 128)
const output = new BigUint64Array(memory.buffer, base + 32 + 128*8, 32)
const rows = readFileSync(vectors)
function reject(reason) {
  console.error('leaf mismatch', reason)
  process.exit(2)
}
args[4] = 0xffffffff
const status = laser_la_leaf_contract(base + 16)
if (status || args[4]) reject('private status ' + status + ' check ' + args[4])
let cases = 0
for (let p = 0; p < rows.length; ++cases) {
  const n = rows[p++], m = rows[p++]
  assert(n <= input.length && m <= output.length)
  input.fill(0n)
  output.fill(0n)
  for (let j = 0; j < n; ++j, p += 8) input[j] = rows.readBigUInt64LE(p)
  args.set([input.byteOffset, input.length, output.byteOffset, output.length, 0xffffffff])
  const status = laser_la_leaf_call(base, base + 8, base + 16)
  if (status || args[4] !== m) reject({cases, status, expected:m, count:args[4]})
  for (let j = 0; j < m; ++j, p += 8) {
    const expected = rows.readBigUInt64LE(p)
    if (expected !== output[j]) reject({cases, op:input[0], j, expected, actual:output[j]})
  }
}
assert(cases > 0)
console.log(cases)
