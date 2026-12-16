const fs = require("node:fs")
const assert = require("node:assert/strict")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const base = w.memory.grow(1) * 65536
let cursor
function words(values) {
  const p = cursor
  cursor += 8 + 4 * values.length
  const view = new Uint32Array(w.memory.buffer, p, 2 + values.length)
  view.set([p + 8, values.length])
  view.set(values, 2)
  return p
}
const vectors = fs.readFileSync(process.argv[3], "utf8").trim().split("\n")
for (const line of vectors) {
  const [args, ...payloads] = line.split("|")
  const [path, source, warned, mapped, syntax] = args.split(" ").map(s => JSON.parse(s))
  const [history, errors, warnings, expected] = payloads.map(s => JSON.parse(s))
  for (const short of [1, 0]) {
    cursor = base + 8
    const loans = [history, errors, warnings].map(words)
    const dst = words(Array(expected.length - short).fill(0))
    assert.equal(w.laser_cli_v_compile_turn(path, source, warned, mapped, ...loans, syntax, dst, base), 0)
    assert.equal(Number(new DataView(w.memory.buffer).getBigInt64(base, true)), short ? -1 : expected.length)
    if (!short) assert.deepEqual([...new Uint32Array(w.memory.buffer, dst + 8, expected.length)], expected)
  }
}
console.log(vectors.length)
