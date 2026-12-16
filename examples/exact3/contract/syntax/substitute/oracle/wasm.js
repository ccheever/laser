const fs = require("node:fs")
const assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("cases.wasm"))).exports
const base = api.memory.grow(8)*65536
const mem = api.memory.buffer
let count = 0
for(const file of ["names","vectors"]) {
  for(const line of fs.readFileSync(file+".txt","utf8").trimEnd().split("\n")) {
    const [want,data] = file=="names"?line.split("|"):[1,line]
    const raw=Buffer.from(data,"hex")
    new Uint32Array(mem,base,2).set([base+32,raw.length])
    new Uint8Array(mem,base+32,raw.length).set(raw)
    const fn=file=="names"?api.laser_cs_su_shown:api.laser_cs_su_replay
    assert.equal(fn(base,base+16),0)
    assert.equal(new Uint32Array(mem,base+16,1)[0],Number(want))
    count++
  }
}
console.log(count)
