const fs = require("node:fs");
const assert = require("node:assert/strict");
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("lower.wasm"))).exports;
const mem = new DataView(w.memory.buffer);
const ptr = mem.byteLength - 8;
const rows = fs.readFileSync("vectors.log","utf8").trim().split("\n").map(x => x.split("\t"));
assert.equal(w.laser_cl_compiler_identity(ptr),0);
assert.equal(mem.getBigUint64(ptr,true), BigInt(rows[0][1]));
for (const [,count,slot,next] of rows.filter(r=>r[0]==="local").slice(-2)) {
  assert.equal(w.laser_cl_next_local(+count,ptr),0);
  assert.equal(mem.getBigUint64(ptr,true),(BigInt(slot)<<32n)|BigInt(next));
}
const suite = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm"))).exports;
const tests = Object.keys(suite).filter(k => k.startsWith("laser_test_cl_"));
assert.equal(tests.length, Number(process.argv[2]));
const bytes = new Uint8Array(suite.memory.buffer);
const result = bytes.length - 8;
for (const name of tests) {
  bytes[result] = 0;
  assert.equal(suite[name](result), 0, name);
  assert.equal(bytes[result], 1, name);
}
console.log(tests.length, "wasm tests and 3 ABI probes passed");
