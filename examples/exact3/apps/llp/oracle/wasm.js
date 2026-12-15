const mod = new WebAssembly.Module(require('fs').readFileSync(process.argv[2] || 'tests.wasm'))
const e = new WebAssembly.Instance(mod).exports
let count = 0
for(const [name,fn] of Object.entries(e)){
    if (!name.startsWith("laser_test_")) continue
    if(fn(16) || new Uint8Array(e.memory.buffer)[16] !== 1) throw Error(name)
    count++
}
if(!count) throw Error('missing exports')
console.log('matched '+count+' Wasm tests')
