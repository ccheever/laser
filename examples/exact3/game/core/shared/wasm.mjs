import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const name = process.argv[2]
const tests = [...readFileSync(name + '_test.lsrk', 'utf8').matchAll(/^pub fn (test_gc_\w+)\(\) -> bool:/gm)]
assert.ok(tests.length)
const { instance } = await WebAssembly.instantiate(readFileSync(name + '.wasm'))
const k = instance.exports
const ret = k.memory.grow(1) * 65536
for (const [, test] of tests) {
  new DataView(k.memory.buffer).setUint8(ret, 0)
  assert.equal(k['laser_' + test](ret), 0, test)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1, test)
}
console.log(name, 'Wasm passed', tests.length, 'imported tests')
