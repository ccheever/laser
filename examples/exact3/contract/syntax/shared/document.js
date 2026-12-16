const assert = require("node:assert/strict")
const fs = require("node:fs")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("document_tests.wasm"))).exports
const ptr = api.memory.grow(1)*65536
const cases = [0,1,7,0x80000000,0xffffffff]
for(const id of cases) {
  assert.equal(api.laser_cs_probe_expr(id,ptr),0)
  assert.equal(new Uint32Array(api.memory.buffer,ptr,1)[0],id===0?0:42)
}
console.log(cases.length,"Wasm expression leases matched")
for(const written of [0,1,2,0xffffffff]) {
  assert.equal(api.laser_cs_probe_attrs(written,ptr),0)
  assert.equal(new Uint32Array(api.memory.buffer,ptr,1)[0],42)
}
console.log("4 Wasm attribute leases matched")
for(const mode of [0,1,2,3,4,5,6,7,8,9]) {
  assert.equal(api.laser_cs_probe_file(mode,ptr),0)
  assert.equal(new Uint32Array(api.memory.buffer,ptr,1)[0],42)
}
console.log("10 Wasm file leases matched")
for(let mode=0;mode<9;mode++) {
  assert.equal(api.laser_cs_probe_rows(mode,ptr),0)
  assert.equal(new Uint32Array(api.memory.buffer,ptr,1)[0],42,"expansion and write mode "+mode)
}
console.log("9 Wasm expansion and write leases matched")
