const fs = require("node:fs")
const assert = require("node:assert/strict")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("bake.wasm"))).exports
const start = w.memory.grow(16) * 65536
const data = new DataView(w.memory.buffer)
const vectors = fs.readFileSync(process.argv[2], "utf8").split("\n").filter(Boolean)
let pos
function slice(bytes) {
  const descriptor = pos
  const p = pos + 8
  data.setUint32(descriptor, p, true)
  data.setUint32(descriptor + 4, bytes.length, true)
  new Uint8Array(w.memory.buffer, p, bytes.length).set(bytes)
  pos = (p + bytes.length + 7) & ~7
  return descriptor
}
for (const line of vectors) {
  const [kind, s, ans] = line.split("\t")
  const input = Buffer.from(s,"hex"), expected = Buffer.from(ans,"hex")
  for (const n of expected.length ? [expected.length,expected.length-1] : [0]) {
    pos = start+8
    const a = slice(input), d = slice(Buffer.alloc(n,0xaa))
    data.setBigInt64(start,-999n,true)
    assert.equal(w["laser_cli_"+kind+"_shape"](a,d,start),0)
    assert.equal(Number(data.getBigInt64(start,true)),n===expected.length?n:-1)
    if (n===expected.length) assert.deepEqual(Buffer.from(w.memory.buffer,d+8,n),expected)
  }
}
console.log("Wasm vectors",vectors.length)
