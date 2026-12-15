import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const {instance: {exports: api}} = await WebAssembly.instantiate(readFileSync(process.argv[2]));
const answer = Number(api.__heap_base.value);
api.memory.grow(1);
const view = new DataView(api.memory.buffer);
view.setUint8(answer, 0);
assert.equal(api.laser_test_lb_imports(answer), 0);
assert.equal(view.getUint8(answer), 1);
