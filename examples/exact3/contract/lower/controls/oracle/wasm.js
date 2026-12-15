const fs = require("node:fs");
const assert = require("node:assert/strict");
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("portable.wasm"))).exports;
const entries = Object.keys(w).filter(name=>name.startsWith("laser_test_cl_controls_batch_"));
assert.equal(entries.length,Number(process.argv[2]));
const addr=w.memory.buffer.byteLength-8;
for(const name of entries){
  new Uint8Array(w.memory.buffer)[addr]=0;
  assert.equal(w[name](addr),0,name);
  assert.equal(new Uint8Array(w.memory.buffer)[addr],1,name);
}
console.log(entries.length,"Wasm batches passed");
