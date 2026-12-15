// Independent Wasm execution for each scalar call used in const evaluation.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("requests.wasm"))).exports;
const ptr = api.memory.grow(1) * 65536;
const mem = Buffer.from(api.memory.buffer);
const all = (1n << 64n) - 1n;
const rows = [];
function sample(id, ...args) {
    const fn = [api.laser_plan_texts_request, api.laser_plan_texts_advance,
        api.laser_plan_texts_category_span][id];
    assert.equal(fn(...args, ptr), 0);
    const row = Buffer.alloc(48);
    [BigInt(id), ...args].forEach((x, i) => row.writeBigUInt64LE(x, i * 8));
    mem.copy(row, 40, ptr, ptr + 8);
    rows.push(row);
}
for (let i = 0n; i <= 8n; i++) sample(2, i);
sample(2, all);
sample(0, 0n, (all-4n)/2n, 0n, all);
sample(0, 0n, (all-4n)/2n+1n, 0n, all);
sample(0, all, all, all, all);
for (const count of [0n, 1n, 2n, 19n, 100n, 0xffffffffn]) {
    for (let pc = 0n; pc <= 2n*count+4n && pc < 256n; pc++) {
        for (const limit of [0n, 59n, 60n, 61n, all]) sample(0, pc, count, 60n, limit);
    }
}
let seed = 7607n;
function next() {
    seed = (seed * 6364136223846793005n + 1n) & all;
    return seed;
}
for (let i = 0; i < 4096; ++i) {
    const n = next() & 0xffffffffn;
    sample(0, next() % (2n*n+5n), n, next(), all);
    sample(1, next(), next(), next());
    sample(1, next(), next() & 0xffffffffn, all);
}
fs.writeFileSync("scalar.bin", Buffer.concat(rows));
