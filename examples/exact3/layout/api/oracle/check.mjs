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
