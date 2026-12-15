const fs = require("node:fs")
const assert = require("node:assert/strict")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const base = w.memory.grow(32) * 65536
const view = new DataView(w.memory.buffer)
let cursor
function slice(bytes, width = 1) {
  const desc = cursor, address = desc + 8
  view.setUint32(desc, address, true)
  view.setUint32(desc + 4, bytes.length / width, true)
  new Uint8Array(w.memory.buffer, address, bytes.length).set(bytes)
  cursor = (address + bytes.length + 7) & ~7
  return desc
}
const vectors = require("node:zlib").gunzipSync(fs.readFileSync(process.argv[3])).toString().trim().split("\n")
for (const line of vectors) {
  const [args,[code,stdout,stderr]] = JSON.parse(line)
  cursor = base + 8
  const argv = slice(Buffer.from(args.map(x => x + "\0").join("")))
  const expected = [Buffer.from(stdout),Buffer.from(stderr)]
  const [out,err] = expected.map(b => slice(Buffer.alloc(b.length, 0x77)))
  const info = slice(Buffer.alloc(12, 0xff), 4)
  assert.equal(w.laser_cli_vocab_run(argv,out,err,info,base), 0)
  assert.equal(Number(view.getBigInt64(base,true)),expected[0].length)
  assert.equal(view.getUint32(info+8,true),code)
  for (const [i,d] of [out,err].entries()) {
    assert.equal(view.getUint32(info+12+i*4,true),expected[i].length)
    assert.deepEqual(Buffer.from(w.memory.buffer,d+8,expected[i].length),expected[i])
  }
}
console.log(vectors.length, "Wasm command results matched")
