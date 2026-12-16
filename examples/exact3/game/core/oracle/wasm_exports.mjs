import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

// An arena changes how the Wasm linker treats private symbols.
// Check every public entry, including ones without an explicit ABI tag.
const src = readFileSync('joined.lsrk', 'utf8')
const names = [...src.matchAll(/^pub fn (\w+)\(/gm)].map(m => 'laser_' + m[1])
const { instance } = await WebAssembly.instantiate(readFileSync('joined.wasm'))
assert.ok(names.length)
for (const name of names) assert.equal(typeof instance.exports[name], 'function', name)
console.log('Wasm exported all', names.length, 'public functions')
