const fs = require('node:fs');
const {exports: api} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('replay.wasm')));
const at = Number(api.__heap_base.value);
api.memory.grow(1);
const bytes = new Uint8Array(api.memory.buffer);
let n = 0;
for (const [name, fn] of Object.entries(api)) {
    if (!name.startsWith('laser_test_ao_')) continue;
    bytes[at] = 0;
    if (fn(at) !== 0 || bytes[at] !== 1) throw Error(name);
    ++n;
}
console.log(n);
