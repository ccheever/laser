import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const result = k.__heap_base.value
k.memory.grow(1)
const tests = Object.keys(k).filter(name => name.startsWith('laser_test_web_'))
assert.ok(tests.length)
for (const test of tests) {
    const ram = Buffer.from(k.memory.buffer)
    ram[result] = 0
    assert.equal(k[test](result),0,test)
    assert.equal(ram[result],1,test)
}
console.log(tests.length)
