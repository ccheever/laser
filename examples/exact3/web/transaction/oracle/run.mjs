import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'

const {instance:{exports:k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]), {})
const names = JSON.parse(readFileSync(process.argv[3], 'utf8')).map(n=>'laser_'+n)
assert.deepEqual(Object.keys(k).filter(n=>n.startsWith('laser_test_web_transaction_')).sort(), [...names].sort())
const ptr = Number(k.__heap_base.value)
if (k.memory.buffer.byteLength < ptr+16) k.memory.grow(1)
for (const name of names) {
    new Uint8Array(k.memory.buffer)[ptr]=0
    try {
        assert.equal(k[name](ptr),0,name)
        assert.equal(new Uint8Array(k.memory.buffer)[ptr],1,name)
    } catch (err) {
        console.error(name)
        throw err
    }
}
console.log(JSON.stringify({passed:names.length,failed:0}))
