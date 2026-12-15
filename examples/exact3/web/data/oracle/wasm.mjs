import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'

const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
const tests = Object.keys(k).filter(key => key.startsWith('laser_test_web_data_'))
assert.equal(tests.length, Number(process.argv[3]))
const heap = Number(k.__heap_base.value)
for (const name of tests) {
    new Uint8Array(k.memory.buffer)[heap] = 0
    assert.equal(k[name](heap), 0, name)
    assert.equal(new Uint8Array(k.memory.buffer)[heap], 1, name)
}
console.log(JSON.stringify({passed: tests.length, bytes: binary.length}))
