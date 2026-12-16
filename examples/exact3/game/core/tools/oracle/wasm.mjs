import fs from 'node:fs'
const {instance} = await WebAssembly.instantiate(fs.readFileSync('tests.wasm'))
const cases = Object.entries(instance.exports).filter(([name])=>name.startsWith('laser_test_gc_tools_'))
if (cases.length !== Number(process.argv[2])) throw Error(Object.keys(instance.exports).join(' '))
const k = instance.exports
const ptr = k.__heap_base.value
k.memory.grow(1)
for (const [name, run] of cases) {
    new Uint8Array(k.memory.buffer)[ptr]=0
    if (run(ptr)!==0 || new Uint8Array(k.memory.buffer)[ptr]!==1) throw Error(name)
}
console.log(cases.length, 'Wasm cases passed')
