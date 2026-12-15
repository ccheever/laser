const fs = require("node:fs");
const assert = require("node:assert/strict");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("page.wasm"))).exports;
const address = api.memory.grow(1) * 65536;
const memory = new Uint8Array(api.memory.buffer);
const cases = fs.readFileSync("page.bin");
let count = 0;
for (const high of [0, 0xffff0000]) {
    for (let low = 0; low <= 65535; ++low) {
        memory[address] = 2;
        assert.equal(api.laser_plan_values_background(high | low, address), 0);
        assert.equal(memory[address], cases[count++], String(high | low));
    }
}
assert.equal(count, cases.length);
console.log("Wasm page matched", count);
