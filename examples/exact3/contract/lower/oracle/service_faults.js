const assert = require("node:assert/strict");
const fs = require("node:fs");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("faults.wasm"))).exports;
const [service, count] = process.argv.slice(2);
const guard = api["laser_cl_" + service + "_guard"];
const ptr = api.memory.buffer.byteLength - 8;
for (let op = 0; op < Number(count); op++) {
  assert.equal(guard(op, 0, ptr), 0);
  assert.equal(new Uint8Array(api.memory.buffer)[ptr], 1);
  // A reserved handle or a local count above u16 must fail the call.
  assert.equal(guard(op, (service === "typed" && op === 5) || (service === "locals" && op === 1) ? 65536 : -1, ptr), 4, "guard " + op);
}
assert.equal(api["laser_cl_" + service + "_capacity"](ptr), 0);
assert.equal(new Uint8Array(api.memory.buffer)[ptr], 1, "capacity or rollback");
console.log(service, count, "contract refusals and capacity test passed");
