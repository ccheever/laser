import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const module = await WebAssembly.compile(readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(module).length, 0)
const { exports } = await WebAssembly.instantiate(module)
const p = exports.__heap_base.value
exports.memory.grow(1)
new Uint32Array(exports.memory.buffer, p, 1)[0] = 0
assert.equal(exports.laser_test_la_block_inline_slot(p), 0)
assert.equal(new Uint32Array(exports.memory.buffer, p, 1)[0], 1)
