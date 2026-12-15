const fs = require("node:fs")
const assert = require("node:assert/strict")
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("loc.wasm"))).exports
const result = wasm.memory.grow(2) * 65536
const view = new DataView(wasm.memory.buffer)
let cursor
function slice(bytes, width = 1) {
  const p = cursor
  view.setUint32(p, p + 8, true)
  view.setUint32(p + 4, bytes.length / width, true)
  new Uint8Array(view.buffer, p + 8, bytes.length).set(bytes)
  cursor = (p + 15 + bytes.length) & ~7
  return p
}
let count = 0
for (const row of fs.readFileSync(process.argv[2],"utf8").trimEnd().split("\n")) {
  cursor = result + 8
  const [kind, raw, expected, rc] = row.split("\t")
  const data = slice(Buffer.from(raw,"hex"))
  if (kind === "table") {
    const plan = slice(Buffer.from(expected,"hex"))
    assert.equal(wasm.laser_cli_source_map_read_development_table(data,plan,slice(Buffer.alloc(32),4),result),0)
    assert.equal(Number(view.getBigInt64(result,true)),Number(rc))
  } else if (kind === "path") {
    assert.equal(wasm.laser_cli_public_path(data,result),0)
    assert.equal(view.getUint8(result),Number(expected === "true"))
  } else {
    const fn = {digest:"plan_digest",label:"contract_revision_label",revision:"contract_revision"}[kind]
    const bytes = Buffer.from(expected,kind === "revision" ? "hex" : "utf8")
    const dst = slice(Buffer.alloc(bytes.length))
    assert.equal(wasm["laser_cli_"+fn](data,dst,result),0)
    assert.equal(Number(view.getBigInt64(result,true)),bytes.length)
    assert.deepEqual(Buffer.from(view.buffer,dst+8,bytes.length),bytes)
  }
  count++
}
console.log(count)
