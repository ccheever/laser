const fs = require('fs');
const e = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const p = e.memory.grow(1) * 65536;
let count = 0;
for (const [name, run] of Object.entries(e)) {
    if (!name.startsWith('laser_test_vfy_')) continue;
    new Uint8Array(e.memory.buffer)[p] = 0;
    if (run(p) !== 0 || new Uint8Array(e.memory.buffer)[p] !== 1) throw Error(name);
    count++;
}
console.log(count);
