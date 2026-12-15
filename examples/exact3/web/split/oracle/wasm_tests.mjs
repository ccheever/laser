import { readFileSync } from 'node:fs'
const {instance} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const tests = Object.keys(api).filter(key => key.startsWith('laser_test_web_split_'))
for (const key of tests) {
    const ptr = api.memory.buffer.byteLength - 16
    new Uint8Array(api.memory.buffer)[ptr] = 0
    if (api[key](ptr) !== 0 || new Uint8Array(api.memory.buffer)[ptr] !== 1)
        throw Error(key)
}
console.log(tests.length)
