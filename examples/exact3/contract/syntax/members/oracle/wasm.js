const assert = require("node:assert/strict")
const fs = require("node:fs")
const tests = fs.readFileSync("wasm_tests.txt","utf8").split("\n")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("cases.wasm"))).exports
const ptr = api.memory.grow(1) * 65536
const result = new Uint32Array(api.memory.buffer,ptr,1)
for (let i=0; i<tests.length; i+=24) {
    result[0] = 0xffffffff
    assert.equal(api["laser_cs_mem_run_"+i](ptr),0,tests[i])
    assert.equal(result[0],0,tests[i+result[0]-1])
}
console.log(tests.length,"wasm32 cases passed")
