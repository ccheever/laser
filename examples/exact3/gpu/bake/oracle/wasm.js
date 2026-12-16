const fs = require("node:fs");
const assert = require("node:assert/strict");
const w = new WebAssembly.Instance(new WebAssembly.Module(
    fs.readFileSync(process.env.S + "/bake.wasm"))).exports;
const p = w.memory.grow(2) * 65536;
let n = 0;
for (const row of fs.readFileSync("oracle/vectors", "utf8").trim().split("\n")) {
    const [kind, src, dst] = row.split(" ");
    if (kind !== "coordinate") continue;
    const input = src.split(",").map(Number);
    const data = new Uint32Array(w.memory.buffer, p);
    data.set([p + 16, input.length + 4, 0, 0, ...input]);
    assert.equal(w.laser_gb_coordinate(p, input.length, p + 8), 0);
    assert.equal(data.slice(4, 4 + data[2]).join(","), dst);
    n++;
}
assert(n);
console.log(n);
const suite = new WebAssembly.Instance(new WebAssembly.Module(
    fs.readFileSync(process.env.S + "/suite.wasm"))).exports;
const q = suite.memory.grow(1) * 65536;
assert.equal(suite.laser_gb_suite(q), 0, "Wasm execution status");
const failed = new Uint32Array(suite.memory.buffer, q, 1)[0];
assert.equal(failed, 0, "failed one-based case " + failed);
