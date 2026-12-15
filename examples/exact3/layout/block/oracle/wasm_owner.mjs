// Keep the K owner and both growable arenas inside the batch call.
import fs from "node:fs";
import assert from "node:assert/strict";

const [module, ...files] = process.argv.slice(2);
const { instance: { exports: api } } = await WebAssembly.instantiate(fs.readFileSync(module));

function replay(bytes, expected) {
    // Lend fresh pages to K. Arena allocation can grow memory during
    // the call, invalidating every view the host used to supply input.
    const start = 65536 * api.memory.grow(1 + Math.ceil(bytes.length / 65536));
    const view = new DataView(api.memory.buffer);
    view.setUint32(start, start + 16, true);
    view.setUint32(start + 4, bytes.length, true);
    view.setUint8(start + 8, 33);
    new Uint8Array(view.buffer, start + 16, bytes.length).set(bytes);
    assert.equal(api.laser_lb_batch(start, start + 8), 0);
    const result = new DataView(api.memory.buffer);
    assert.equal(result.getUint8(start + 8), expected);
    assert.deepEqual(new Uint8Array(result.buffer, start + 16, bytes.length), new Uint8Array(bytes));
}
assert.equal(files.length, 2);
for (const file of files) {
    const bytes = fs.readFileSync(file);
    assert(bytes.length > 4);
    replay(bytes, 1);
    // An unrecognized operation must not silently pass.
    replay(Uint8Array.of(1, 0, 0, 0, 0), 0);
}
console.log("Both owner traces matched and both invalid tags were rejected");
