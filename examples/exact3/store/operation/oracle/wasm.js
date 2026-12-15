const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const { exports: api } = new WebAssembly.Instance(mod);
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_op_"));
if (!tests.length) throw Error("missing K tests");
// Reserve one page for the module's lifetime, above its data and stack.
// The wasm32 ABI passes a slice as a pointer to two little-endian u32s.
const slice = api.memory.grow(1) * 65536;
const workspace = slice + 8;
const capacity = 24900;
const result = workspace + capacity;
const view = new DataView(api.memory.buffer);
view.setUint32(slice, workspace, true);
view.setUint32(slice + 4, capacity, true);
let loans = 0;
for (const name of tests) {
    const bytes = new Uint8Array(api.memory.buffer);
    bytes[result] = 0;
    let status;
    if (api[name].length === 2) {
        bytes.fill(0xa5, workspace, result);
        status = api[name](slice, result);
        loans++;
    } else {
        status = api[name](result);
    }
    if (status || bytes[result] !== 1) throw Error(name + " status " + status);
}
if (!loans) throw Error("no scratch loans");
console.log(JSON.stringify({passed: tests.length, loans, capacity, bytes: fs.statSync(process.argv[2]).size}));
