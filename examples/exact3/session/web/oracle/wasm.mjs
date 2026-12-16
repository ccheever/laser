import fs from 'node:fs';
const module = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const { exports } = new WebAssembly.Instance(module);
const end = exports.memory.buffer.byteLength;
exports.memory.grow(1);
let passed = 0;
for (const [name, fn] of Object.entries(exports)) {
  if (!name.startsWith('laser_test_sw_')) continue;
  const mem = new Uint8Array(exports.memory.buffer);
  mem[end] = 0;
  try {
    if (fn(end) !== 0 || mem[end] !== 1) throw Error(name);
  } catch (error) { throw Error(name, {cause: error}); }
  passed++;
}
if (!passed) throw Error('missing test exports');
console.log(passed);
