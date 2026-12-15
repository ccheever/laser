const fs = require("node:fs")
const assert = require("node:assert/strict")
const code = fs.readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(code)).exports
const base = w.memory.grow(8) * 65536
const data = new DataView(w.memory.buffer)
const result = base
let pos
function slice(bytes, width = 1) {
  const descriptor = pos
  const p = pos + 8
  data.setUint32(descriptor, p, true)
  data.setUint32(descriptor + 4, bytes.length / width, true)
  new Uint8Array(w.memory.buffer, p, bytes.length).set(bytes)
  pos = (p + bytes.length + 7) & ~7
  return descriptor
}
function call(name, ...args) {
  data.setBigInt64(result, -1234n, true)
  assert.equal(w["laser_cli_" + name](...args, result), 0, name)
  return Number(data.getBigInt64(result, true))
}
const bytes = x => Buffer.from(x === "-" ? "" : x, "hex")
const vectors = fs.readFileSync(process.argv[3], "utf8").split("\n").filter(Boolean)
for (const [i, line] of vectors.entries()) {
  pos = base + 8
  const [kind, ...args] = line.split("\t")
  const expected = bytes(args.pop())
  const width = kind === "cap" ? 4 : 1
  const dst = slice(Buffer.alloc(expected.length, 0xab), width)
  let n
  if (kind === "diff") {
    const [path, a, b] = args.map(x => slice(bytes(x)))
    const words = slice(Buffer.alloc(5500 * 4), 4)
    const need = slice(Buffer.alloc(16), 8)
    n = call("unified", path, a, b, words, dst, need)
    assert.equal(data.getBigUint64(need + 16, true), BigInt(expected.length))
  } else if (kind === "cap") {
    const rows = bytes(args[1])
    const slots = slice(Buffer.alloc(rows.length / 9), 4)
    n = call("cap_diagnostics", slice(bytes(args[0])), slice(rows, 4), slots, dst)
  } else {
    const text = slice(bytes(args.pop()))
    const fields = args.map(Number)
    if (kind === "quote") n = call("quoted", text, ...fields, dst)
    else if (kind === "excerpt") {
      const phase = fields.shift()
      n = call("excerpt", Number(phase !== 0), ...fields, phase, text, dst)
    } else throw Error(kind)
  }
  assert.equal(n * width, expected.length, "size at vector " + i)
  assert.deepEqual(Buffer.from(w.memory.buffer, dst + 8, expected.length), expected, "bytes at vector " + i)
}
console.log("Wasm vectors", vectors.length)
