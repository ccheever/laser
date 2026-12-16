// Use the same public offsets as the native probe with Wasm32 descriptors.
const fs = require("node:fs")
const assert = require("node:assert/strict")
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(wasm).exports
const input = fs.readFileSync(process.argv[3])
const n = input.length
const words = 16 * (n + 2)
const base = k.memory.grow(Math.ceil((128 + 4 * words + 6 * n + 1024) / 65536)) * 65536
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
const strings = desc(base + 16, word(raw) + n, n + 512)
const dst = desc(base + 24, word(strings) + n + 512, 4 * n + 512)
new Uint8Array(k.memory.buffer, word(raw), n).set(input)
assert.equal(k.laser_at_catalogue_manifest(raw, events, strings, dst, result), 0)
const length = Number(view().getBigInt64(result, true))
assert(Math.abs(length) <= word(dst + 4))
process.stdout.write(Buffer.from([Number(length < 0)]))
process.stdout.write(Buffer.from(k.memory.buffer, word(dst), Math.abs(length)))
