const fs = require("node:fs")
const assert = require("node:assert/strict")
const vm = require("node:vm")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("trial.wasm"))).exports
const base = w.memory.grow(1) * 65536
// Run an isolated copy with a deadline in case a changed loop stops making progress.
assert.equal(vm.runInNewContext("test(base)", {test:w.laser_cli_trial,base}, {timeout:30000}), 0)
assert.equal(new Uint32Array(w.memory.buffer,base,1)[0], 0)
