// Check the actual freestanding module and the two words of LuWide.
import { strict as assert } from 'node:assert'
import { readFileSync } from 'node:fs'

const mod = new WebAssembly.Module(readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const { memory, __heap_base, laser_lu_product } = new WebAssembly.Instance(mod).exports
const ptr = __heap_base.value
if (ptr + 16 > memory.buffer.byteLength) memory.grow(1)
const result = new DataView(memory.buffer, ptr, 16)
let products = 0
function check(a, b) {
  assert.equal(laser_lu_product(a, b, ptr), 0)
  const value = (result.getBigUint64(0, true) << 64n) | result.getBigUint64(8, true)
  assert.equal(value, a * b, `product of ${a} and ${b}`)
  products++
}

const operands = new Set([0n, 1n, (1n << 64n) - 1n])
for (const bit of [15n, 16n, 31n, 32n, 47n, 48n, 63n]) {
  for (const delta of [-1n, 0n, 1n]) operands.add((1n << bit) + delta)
}
for (const a of operands) for (const b of operands) check(a, b)
let seed = 0x7d1f87de139f5463n
function next() {
  seed = BigInt.asUintN(64, seed * 6364136223846793005n + 1442695040888963407n)
  return seed
}
for (let i = 0; i < 65536; i++) check(next(), next())
console.log(JSON.stringify({ products, imports: 0, exports: WebAssembly.Module.exports(mod).length }))
