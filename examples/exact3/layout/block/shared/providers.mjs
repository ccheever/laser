import {readFileSync} from "node:fs";
import assert from "node:assert/strict";

const [, , path, ...names] = process.argv;
const {instance:{exports:api}} = await WebAssembly.instantiate(readFileSync(path));
const result = Number(api.__heap_base.value);
api.memory.grow(1);
assert.ok(names.length);
for (const name of names) {
    new DataView(api.memory.buffer).setUint8(result, 0);
    assert.equal(api["laser_" + name](result), 0, name);
    assert.equal(new DataView(api.memory.buffer).getUint8(result), 1, name);
}
