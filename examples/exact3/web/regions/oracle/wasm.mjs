import {readFileSync} from 'node:fs'
const {instance} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const tests = Object.keys(api).filter(key => key.startsWith('laser_test_web_regions_'))
for (const key of tests) {
    const ptr = api.memory.buffer.byteLength - 16
    const mem = new Uint8Array(api.memory.buffer)
    mem[ptr] = 0
    if (api[key](ptr) || !new Uint8Array(api.memory.buffer)[ptr]) throw Error(key)
}
console.log(tests.length)
