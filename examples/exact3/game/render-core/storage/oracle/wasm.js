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
// Probe the last legal chunk directory without placing 8 MiB on a K
// test stack. The descriptor is the wasm32 (pointer, length) loan.
if (process.argv[2] === "subset" && !api.laser_rc_chunks_take) process.exit(0);
const maximum=8388607;
const heap=api.memory.grow(129)*65536;
const view=new DataView(api.memory.buffer);
view.setUint32(heap,heap+64,true);
view.setUint32(heap+4,maximum,true);
const status=api.laser_rc_chunks_take(heap,maximum,heap+16);
if(status || view.getBigUint64(heap+16,true)!==(BigInt(maximum)<<32n) ||
    view.getUint8(heap+64)!==1) throw Error("last directory cannot reuse chunk zero");
