import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance} = await WebAssembly.instantiate(readFileSync('test_provider.wasm'))
const {memory, laser_fx_check_provider: check} = instance.exports
const p = memory.grow(1) * 65536
const w = new Uint32Array(memory.buffer, p, 1)
w[0] = 99
assert.equal(check(p), 0)
assert.equal(w[0], 0)
