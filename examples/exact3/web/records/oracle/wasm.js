const fs = require("node:fs");
const code = fs.readFileSync(process.argv[2]);
const api = new WebAssembly.Instance(new WebAssembly.Module(code)).exports;
const pos = api.memory.buffer.byteLength;
api.memory.grow(1);
const names = Object.keys(api).filter(name => name.startsWith("laser_test_web_"));
for (const name of names) {
  new Uint8Array(api.memory.buffer)[pos] = 0;
  let status;
  try {
    status = api[name](pos);
  } catch (cause) {
    throw new Error(name, { cause });
  }
  if (status || new Uint8Array(api.memory.buffer)[pos] !== 1) {
    throw new Error(name);
  }
}
if (!names.length) throw new Error("Missing replay exports");
console.log(names.length);
