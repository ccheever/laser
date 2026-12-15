import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const [wasm, file] = process.argv.slice(2)
const { instance } = await WebAssembly.instantiate(readFileSync(wasm))
const { memory, laser_la_joined_host, __heap_base } = instance.exports
const base = __heap_base.value
memory.grow(1)
const args = new Uint32Array(memory.buffer, base, 8)
const inputs = new Uint8Array(memory.buffer, base + 32, 504)
const dst = new Uint32Array(memory.buffer, base + 536, 23)
const cases = readFileSync(file)
assert(cases.length > 0 && cases.length % 596 === 0)
for (let at = 0; at < cases.length; at += 596) {
  args.set([base + 32, 91, base + 396, 35, base + 536, 23, 0xffffffff])
  inputs.set(cases.subarray(at, at + 504))
  dst.fill(0xdeadbeef)
  assert.equal(laser_la_joined_host(base, base + 8, base + 16, base + 24), 0)
  assert.equal(args[6], 23)
  for (let j = 0; j < 23; ++j) {
    assert.equal(dst[j], cases.readUInt32LE(at + 504 + j * 4), `case ${at / 596} field ${j}`)
  }
}
console.log('wasm32 matches Rust on', cases.length / 596, 'joined host styles')
