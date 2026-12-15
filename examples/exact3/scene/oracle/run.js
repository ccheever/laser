const fs = require('node:fs')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('scene.wasm'))).exports
const ptr = api.__heap_base.value
if (ptr < 1048576) throw Error("missing Wasm stack reservation")
api.memory.grow(1)
for (const group of process.argv.slice(2)) {
    if (!api["laser_test_scene_vector_"+group]) throw Error("missing Wasm replay for "+group)
}
let count = 0
for (const name of Object.keys(api).filter(n => n.startsWith('laser_test_scene_'))) {
    const data = new Uint8Array(api.memory.buffer)
    data[ptr] = 0
    const status = api[name](ptr)
    if (status || data[ptr] !== 1) throw Error(name+' status '+status+' value '+data[ptr])
    count++
}
if (!count) throw Error('missing tests')
console.log(count+' wasm32 tests passed')
