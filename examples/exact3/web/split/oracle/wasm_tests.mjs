import { readFileSync } from 'node:fs'
const {instance} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const tests = Object.keys(api).filter(key => key.startsWith('laser_test_web_split_'))
const words = new Set(process.argv.slice(3).map(name => 'laser_' + name))
for (const key of words) if (!tests.includes(key)) throw Error(key)
for (const key of tests) {
    const ptr = api.memory.buffer.byteLength - 16
    const word = words.has(key)
    new DataView(api.memory.buffer).setUint32(ptr, 0xffffffff, true)
    if (api[key](ptr) !== 0) throw Error(key)
    const view = new DataView(api.memory.buffer)
    if (word ? view.getUint32(ptr, true) !== 0 : view.getUint8(ptr) !== 1)
        throw Error(key)
}
console.log(tests.length)
