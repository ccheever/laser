// Use the same public offsets as the native probe with Wasm32 descriptors.
const fs = require("node:fs")
const assert = require("node:assert/strict")
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(wasm).exports
const input = fs.readFileSync(process.argv[3])
const n = input.length
const words = 16 * (n + 2)
const base = k.memory.grow(Math.ceil((128 + 4 * words + 6 * n) / 65536)) * 65536
const view = () => new DataView(k.memory.buffer)
const word = p => view().getUint32(p, true)
const store = (p, x) => view().setUint32(p, x, true)
function desc(p, start, length) {
  store(p, start)
  store(p + 4, length)
  return p
}
const result = base + 32
const events = desc(base, base + 128, words)
const raw = desc(base + 8, word(events) + 4 * words, n)
const strings = desc(base + 16, word(raw) + n, n)
const dst = desc(base + 24, word(strings) + n, 4 * n)
new Uint8Array(k.memory.buffer, word(raw), n).set(input)
assert.equal(k.laser_base_toml_sorted(raw, events, strings, result), 0)
const used = Number(view().getBigInt64(result, true))
assert(used > 0 && used <= words)
store(events + 4, used)
const event = i => {
  assert(i < used)
  return word(word(events) + 4 * i)
}
assert.equal(k.laser_at_lock_project_common(events, strings, result), 0)
const packages = word(result)
assert(packages)
let remaining = event(packages + 8)
let node = 0
do {
  if (node) {
    assert(remaining-- > 0)
    assert.equal(k.laser_at_lock_project_package(events, strings, node, result), 0)
    assert.equal(word(result), 0)
    assert(word(result + 4) && word(result + 8))
  }
  assert.equal(k.laser_at_lock_document(events, strings, node, dst, result), 0)
  const len = Number(view().getBigInt64(result, true))
  assert(len >= 0 && len <= 4 * n)
  const record = Buffer.alloc(4 + len)
  record.writeUInt32LE(len, 0)
  record.set(new Uint8Array(k.memory.buffer, word(dst), len), 4)
  process.stdout.write(record)
  node = node ? event(node + 11) : event(packages + 10)
} while (node)
assert.equal(remaining, 0)
