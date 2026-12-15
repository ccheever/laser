// Replay the Rust observation sequence against the joined Wasm instance.
// Re-encode each answer from its projected rows, without parsing any input.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const [file, vectors] = process.argv.slice(2)
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(file))).exports
const base = k.memory.grow(1) * 65536
const mem = Buffer.from(k.memory.buffer)
mem.fill(0, base)
const ret = base + 64
function loan(i, offset, length) {
  const desc = base + i * 8
  mem.writeUInt32LE(base + offset, desc)
  mem.writeUInt32LE(length, desc + 4)
  return desc
}
const words = loan(0, 128, 256)
const data = loan(1, 2048, 8192)
const key = loan(2, 10240, 5)
const rows = loan(3, 12288, 1024)
const ptr = x => mem.readUInt32LE(x)
const at = (x, i) => mem.readUInt32LE(ptr(x) + 4 * i)
function call(name, ...args) {
  mem.writeUInt32LE(0xabababab, ret)
  assert.equal(k['laser_ct_' + name](...args, ret), 0, name)
  return mem.readUInt32LE(ret)
}
function select(site) {
  site.forEach((value, i) => mem.writeUInt32LE(value, ptr(key) + 4 * i))
}
function payload(n) {
  assert.ok(n <= 1024 && n % 4 === 0)
  const bytes = []
  const word = x => bytes.push(x & 255, x >>> 8 & 255, x >>> 16 & 255, x >>> 24)
  for (let j = 0; j < n; j += 4) {
    const tag = at(rows, j)
    const start = at(rows, j + 1)
    const count = at(rows, j + 2)
    const aux = at(rows, j + 3)
    assert.ok(tag <= 13)
    if (tag !== 13) bytes.push(tag)
    if (tag === 0) word(count)
    if ([1, 2, 10, 13].includes(tag)) {
      assert.ok(start + count <= at(words, 1))
      word(count)
      bytes.push(...mem.subarray(ptr(data) + start, ptr(data) + start + count))
    }
    if (tag >= 7 && tag <= 9) assert.equal(count, 1)
    if (tag === 9) word(aux)
    if (tag === 1 || tag === 11) bytes.push(aux)
    if (tag === 11 && aux) word(count)
  }
  return Buffer.from(bytes)
}
const seen = new Map()
const values = []
let answers = 0
for (const line of fs.readFileSync(vectors, 'utf8').trimEnd().split('\n')) {
  const parts = line.split('\t')
  if (parts[0] !== 'surface') continue
  const enabled = Number(parts[1])
  const site = parts.slice(2, 7).map(Number)
  const bytes = Buffer.from(parts[7], 'hex')
  assert.ok(bytes.length <= 8192)
  const args = loan(4, 16384, bytes.length)
  bytes.copy(mem, ptr(args))
  select(site)
  assert.equal(call('sink_surface_arguments', words, data, enabled, key, args, values.length), 0)
  assert.deepEqual(mem.subarray(ptr(args), ptr(args) + bytes.length), bytes)
  values.push(bytes)
  if (enabled) seen.set(site.join('/'), site)
  assert.equal(at(words, 0), Number(parts[8]))
  const expected = parts[9] === '-' ? [] : parts[9].split(',').map(Number)
  assert.equal(expected.length, seen.size)
  let index = 0
  for (const current of seen.values()) {
    select(current)
    const id = call('component_types_surface_arguments', words, key)
    assert.equal(id, expected[index++])
    mem.fill(0xcd, ptr(rows), ptr(rows) + 4096)
    const n = call('surface_types', words, key, data, rows)
    if (id === 0xffffffff) assert.equal(n, id)
    else assert.deepEqual(payload(n), values[id])
    answers++
  }
}
assert.equal(values.length, 27)
console.log(JSON.stringify({visits: values.length, answers, sites: seen.size}))
