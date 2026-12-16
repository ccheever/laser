const fs = require("fs");
const m = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const p = m.memory.buffer.byteLength;
m.memory.grow(1);
const view = new DataView(m.memory.buffer);
let count = 0;
for (const [name, fn] of Object.entries(m)) {
    if (!name.startsWith("laser_test_lo_cli_")) continue;
    view.setUint8(p, 0);
    if (require("node:vm").runInNewContext("fn(p)", {fn,p}, {timeout:3000}) !== 0 || view.getUint8(p) !== 1) throw Error(name);
    count++;
}
if (!count) throw Error("no replay exports");
console.log(count);
