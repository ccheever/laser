const fs = require("node:fs")
const assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm"))).exports
const slot = api.memory.grow(1) * 65536
const data = new Uint8Array(api.memory.buffer)
const names = fs.readFileSync("names.txt","utf8").trim().split("\n")
names.forEach((name, i) => {
  data[slot] = 0
  assert.equal(api.laser_cs_tree_run_test(i, slot), 0, name)
  assert.equal(data[slot], 1, name)
})
console.log(names.length, "wasm parity tests passed")
