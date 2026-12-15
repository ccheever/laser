import fs from 'node:fs'
import assert from 'node:assert/strict'
import path from 'node:path'

// Each wasm module has its own memory. Keep the loans in pages supplied
// by the caller and reacquire each view after a call that can grow memory.
function load(name) {
  const wasm = fs.readFileSync(path.join(process.argv[2], name + '.wasm'))
  const e = new WebAssembly.Instance(new WebAssembly.Module(wasm)).exports
  const base = e.memory.grow(2) * 65536
  let next = base + 8
  function slice(n, width = 1) {
    const desc = next
    next += 8 + Math.ceil(n * width / 8) * 8
    assert(next <= base + 131072)
    new Uint32Array(e.memory.buffer, desc, 2).set([desc + 8, n])
    return desc
  }
  function bytes(ptr) {
    const [at, n] = new Uint32Array(e.memory.buffer, ptr, 2)
    return new Uint8Array(e.memory.buffer, at, n)
  }
  function call(name, ...args) {
    assert.equal(e['laser_' + name](...args, base), 0, name)
    return new Uint32Array(e.memory.buffer, base, 1)[0]
  }
  function data(input) {
    const s = slice(input.length)
    bytes(s).set(input)
    return s
  }
  function view(s, type) {
    const [at, n] = new Uint32Array(e.memory.buffer, s, 2)
    return new type(e.memory.buffer, at, n)
  }
  return { slice, call, data, view }
}

const p = load('provider')
const l = load('loader')
const plan = Buffer.from(fs.readFileSync('oracle/launch.hex', 'utf8').replace(/\s/g, ''), 'hex')
const src = p.data(plan)
const empty = p.slice(0)
const header = p.slice(204, 8)
const cells = p.slice(2048, 8)
const storage = p.slice(4096)
const scratch = p.slice(4096, 4)
const decode = (s, dst) => p.call('plan_adapter_decode', s, (1n << 60n) - 1n, 0n,
                                0, empty, 0, scratch, header, dst, storage)
assert.notEqual(decode(p.data(plan.subarray(0, -1)), cells), 0)
assert.equal(decode(src, empty), 36)
assert.equal(decode(src, cells), 0)
const h = p.view(header, BigUint64Array)
assert.equal(h[48], 1n)
const state = l.slice(5, 4)
assert.equal(l.call('loader_plan_begin', l.data(plan), 0, state), 1)
const copy = (s, type) => {
  const data = p.view(s, type)
  const dst = l.slice(data.length, type.BYTES_PER_ELEMENT)
  l.view(dst, type).set(data)
  return dst
}
const row = l.slice(2656, 4)
const args = [copy(header, BigUint64Array), copy(cells, BigUint64Array),
              copy(storage, Uint8Array), l.slice(1024, 4), row, l.slice(4120, 4)]
assert.equal(l.call('loader_derive', ...args), 1)
assert.deepEqual([...l.view(row, Uint32Array).slice(7, 10)], [0, 0, 0])
assert.equal(l.call('loader_derive', ...args), 0)

const out = p.slice(32)
const lookup = (op, name, other) => p.call('plan_semantics_lookup', empty, empty,
  p.data(Buffer.from(name)), other, op, 0, 0, 0, header, out)
assert.equal(lookup(8, '2,+3,bad,4294967296', empty), 2)
assert.deepEqual([...p.view(header, BigUint64Array).slice(0, 2)], [2n, 3n])
const pages = p.data([6, 1, 0, 0, 0, 2, 1, 0, 0, 0, 97])
assert.equal(lookup(9, '@static', pages), 1)
assert.equal(p.view(header, BigUint64Array)[0], 1n << 32n)
assert.equal(p.view(out, Uint8Array)[0], 97)
console.log(JSON.stringify({ decoded: 1, truncated: 1, capacity: 1, rows: 1, lookups: 2 }))
