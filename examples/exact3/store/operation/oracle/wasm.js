const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const { exports: api } = new WebAssembly.Instance(mod);
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_op_"));
if (!tests.length) throw Error("missing K tests");
const result = api.memory.grow(1) * 65536;
for (const name of tests) {
    const bytes = new Uint8Array(api.memory.buffer);
    bytes[result] = 0;
    const status = api[name](result);
    if (status || bytes[result] !== 1) throw Error(name + " status " + status);
}
console.log(JSON.stringify({passed: tests.length, bytes: fs.statSync(process.argv[2]).size}));
