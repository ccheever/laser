import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {exports:w} = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.env.S + "/suite.wasm")))
const ptr = w.memory.grow(1)*65536
const value = new Uint32Array(w.memory.buffer, ptr, 1)
value[0] = 0xffffffff
assert.equal(w.laser_gt_run(ptr), 0)
assert.equal(value[0], 0)
