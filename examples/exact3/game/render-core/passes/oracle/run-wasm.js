const fs = require("node:fs");
const moduleBytes = fs.readFileSync("tests.wasm");
const {exports: api} = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes));
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_rc_"));
if (!tests.length) throw Error("no replay exports");
const result = api.memory.grow(1) * 65536;
for (const name of tests) {
  const status = api[name](result);
  if (status || new Uint8Array(api.memory.buffer)[result] !== 1) {
    throw Error(name + " failed with status " + status);
  }
  new Uint8Array(api.memory.buffer)[result] = 0;
}
console.log(tests.length);
