import fs from 'node:fs';
import assert from 'node:assert/strict';

function load(file) {
    const module = new WebAssembly.Module(fs.readFileSync(file));
    assert.deepEqual(WebAssembly.Module.imports(module), []);
    return new WebAssembly.Instance(module).exports;
}

const rust = load(process.argv[2]);
const k = load(process.argv[3]);
const vectors = fs.readFileSync("oracle/vectors.lsrk", "utf8");
const at = k.memory.grow(1) * 65536;
const rows = Array.from(vectors.matchAll(/let d=gpw_drive\((\d+)\)/g), m => Number(m[1]));
assert.equal(rows.length, 13);
for (const n of rows) {
    assert.equal(k.laser_painter_steps(n, at), 0);
    assert.equal(new DataView(k.memory.buffer).getUint32(at, true), rust.painter_steps(n));
}
rust.waits();
console.log(rows.length);
