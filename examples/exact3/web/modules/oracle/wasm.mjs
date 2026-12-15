import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance:{exports:k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const tests = Object.keys(k).filter(key=>key.startsWith("laser_test_web_modules_"))
assert.equal(tests.length,Number(process.argv[3]))
const result=k.memory.grow(1)*65536+65528
const failures=[]
for (const name of tests) {
    new Uint8Array(k.memory.buffer)[result]=0
    const status=k[name](result)
    if (status || new Uint8Array(k.memory.buffer)[result]!==1) failures.push(name)
}
console.log(JSON.stringify({passed:tests.length-failures.length,failures}))
if (failures.length) process.exitCode=1
