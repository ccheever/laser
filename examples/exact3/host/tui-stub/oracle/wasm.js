const fs = require("node:fs");
const bytes = fs.readFileSync(process.argv[2]);
const mod = new WebAssembly.Module(bytes);
const api = new WebAssembly.Instance(mod, {}).exports;
const pos = api.memory.grow(1) * 65536;
// Arena allocation can grow memory and detach the old buffer during a call.
const result = () => new Uint8Array(api.memory.buffer, pos, 1);
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_tui_"));
for (const name of tests) {
    result()[0] = 0;
    if (api[name](pos) !== 0 || result()[0] !== 1) throw Error(name);
}
if (!tests.length) throw Error("empty suite");
console.log(tests.length);
