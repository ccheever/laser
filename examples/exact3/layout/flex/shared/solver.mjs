import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance} = await WebAssembly.instantiate(readFileSync('test_solver.wasm'))
const {memory, laser_fx_check_solver: check, laser_fx_guard_solver: guard} = instance.exports
const p = memory.grow(1) * 65536
const w = new Uint32Array(memory.buffer, p, 1)
w[0] = 99
assert.equal(guard(5, 0, p), 4)
assert.equal(guard(2, 3, p), 4)
assert.equal(w[0], 99)
assert.equal(guard(4, 2, p), 0)
assert.equal(w[0], 1)
assert.equal(check(p), 0)
assert.equal(w[0], 0)
const {laser_fx_guard_init: init, laser_fx_guard_paths: paths} = instance.exports
assert.equal(init(2, 1, p), 4)
assert.equal(init(1, 3, p), 4)
assert.equal(init(1, 2, p), 0)
assert.equal(w[0], 4)
assert.equal(paths(9, 2, p), 4)
assert.equal(paths(10, 1, p), 4)
assert.equal(paths(10, 2, p), 0)
