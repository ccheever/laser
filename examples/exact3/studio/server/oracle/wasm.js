const bytes = require("node:fs").readFileSync(process.argv[2]);
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_"));
if (!tests.length) throw Error("No test exports");
const start = api.memory.grow(1) * 65536;
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[start] = 0;
  if (api[name](start) || new Uint8Array(api.memory.buffer)[start] !== 1)
    throw Error(name);
}
console.log(tests.length);
