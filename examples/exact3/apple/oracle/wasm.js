const fs = require("node:fs");
const binary = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const api = new WebAssembly.Instance(binary).exports;
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_apple_"));
if (!tests.length) throw new Error("no exported Apple tests");
const ptr = api.memory.grow(1) * 65536;
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[ptr] = 0;
  if (api[name](ptr) || new Uint8Array(api.memory.buffer)[ptr] !== 1) throw new Error(name);
}
console.log(tests.length);
