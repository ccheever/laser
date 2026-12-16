// Replay the owner map on wasm32: every K test, then seeded package maps
// and paths against an independent model of Rust Units::owner_by_directory
// (a map from directory to name where the last package in name order
// wins) and Units::owner (the path, each prefix before a slash from the
// longest, then the root, counting each tested directory). Exits nonzero
// on the first difference.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const rounds = Number(process.argv[3] || 20000)
const MASK = 0xffffffffffffffffn
const TOP = 0x8000000000000000n
let api, base
function fresh() {
  api = new WebAssembly.Instance(mod).exports
  base = api.memory.grow(1) * 65536
}
fresh()

let seed = 0x0a3e_d1c7_2026_1216n
function next() {
  seed ^= seed << 13n; seed &= MASK
  seed ^= seed >> 7n
  seed ^= seed << 17n; seed &= MASK
  return seed
}
const below = n => Number(next() % BigInt(n))
const span = (start, count) => BigInt(start) << 32n | BigInt(count)

// Slices are {ptr, len} headers; the result goes to the last pointer.
function call(name, args) {
  let at = base + 16
  const plan = []
  for (const a of args) {
    const width = { u8: 1, u32: 4, u64: 8 }[a.kind]
    plan.push([a, at])
    at += 8 + Math.ceil(a.data.length * width / 8) * 8 + 8
  }
  const extra = at - api.memory.buffer.byteLength
  if (extra > 0) api.memory.grow(Math.ceil(extra / 65536))
  const b = Buffer.from(api.memory.buffer)
  b.fill(0x21, base, at)
  for (const [a, p] of plan) {
    b.writeUInt32LE(p + 8, p)
    b.writeUInt32LE(a.data.length, p + 4)
    if (a.kind === 'u8') Buffer.from(a.data).copy(b, p + 8)
    else if (a.kind === 'u32') a.data.forEach((v, i) => b.writeUInt32LE(v, p + 8 + i * 4))
    else a.data.forEach((v, i) => b.writeBigUInt64LE(v, p + 8 + i * 8))
  }
  const code = api['laser_' + name](...plan.map(([, p]) => p), base)
  assert.equal(code, 0, name)
  const out = Buffer.from(api.memory.buffer)
  for (const [a, p] of plan) {
    if (!a.edit) continue
    if (a.kind === 'u32') a.data = a.data.map((_, i) => out.readUInt32LE(p + 8 + i * 4))
  }
  return name === 'lo_owner_selftest' ? out.readUInt32LE(base) : out.readBigUInt64LE(base)
}
const u8 = data => ({ kind: 'u8', data })
const u32 = (data, edit = false) => ({ kind: 'u32', data, edit })
const u64 = data => ({ kind: 'u64', data })
const bytes = s => [...Buffer.from(s, 'latin1')]

// The model of Units::owner: [checks, one plus the owner or 0].
function owner(map, path) {
  const tried = [path]
  for (let end = path.length - 1; end >= 0; --end) if (path[end] === '/') tried.push(path.slice(0, end))
  tried.push('')
  for (let i = 0; i < tried.length; ++i) if (map.has(tried[i])) return [i + 1, map.get(tried[i]) + 1]
  return [tried.length, 0]
}

assert.equal(call('lo_owner_selftest', []), 0)
for (const name of ['closest', 'none', 'shared', 'sizes', 'refusals', 'full', 'ends']) {
  assert.equal(api['laser_test_lo_owner_' + name](base), 0, name)
  assert.equal(Buffer.from(api.memory.buffer).readUInt8(base) & 1, 1, name)
}
const PIECES = ['a', 'b', 'apps', 'app', 'core', 'x', '.', 'é', 'ab', 'a b', '']
const piece = () => PIECES[below(PIECES.length)]
const dirOf = () => below(5) === 0 ? '' : Array.from({ length: 1 + below(3) }, piece).join('/')
let calls = 0, refused = 0, owned = 0, broken = 0, shortTables = 0
for (let r = 0; r < rounds; ++r) {
  // Packages in name order over one text, each directory then name.
  const n = below(9)
  const text = []
  const pairs = []
  const dirs = []
  const map = new Map()
  for (let i = 0; i < n; ++i) {
    const dir = below(4) === 0 && dirs.length ? dirs[below(dirs.length)] : dirOf()
    dirs.push(dir)
    map.set(dir, i)
    // Reuse an earlier span of the same bytes sometimes.
    const at = Buffer.from(text).toString('latin1').indexOf(dir)
    if (below(2) === 0 && at >= 0 && Buffer.from(text.slice(at, at + Buffer.byteLength(dir, 'latin1'))).toString('latin1') === dir) {
      pairs.push(span(at, Buffer.byteLength(dir, 'latin1')))
    } else {
      pairs.push(span(text.length, Buffer.byteLength(dir, 'latin1')))
      text.push(...bytes(dir))
    }
    const name = 'p' + i
    pairs.push(span(text.length, name.length))
    text.push(...bytes(name))
  }
  // A root directory may also be the empty span at the end of the text.
  if (below(4) === 0) dirs.forEach((dir, i) => { if (dir === '') pairs[2 * i] = span(text.length, 0) })
  const need = 2 * n + 1
  // A refused projection: odd count or a word outside the text.
  if (below(8) === 0) {
    const odd = below(2) === 0 || n === 0
    const w = odd ? pairs.concat([span(0, 0)]) : pairs.slice()
    let expected = TOP
    if (!odd) {
      const i = below(w.length)
      w[i] = [span(text.length + 1, 0), span(below(text.length + 1), text.length + 1), MASK][below(3)]
      expected = TOP | BigInt(i + 1)
    }
    const slots = u32(Array(need + 2).fill(9), true)
    assert.equal(call('lo_owner_build_abi', [u64(w), u8(text), slots]), expected, `refusal ${r}`)
    assert(slots.data.every(v => v === 9))
    calls++; refused++
    continue
  }
  const room = below(5) === 0 ? below(need) : need + (below(3) === 0 ? below(40) : 0)
  const slots = u32(Array(room).fill(9), true)
  assert.equal(call('lo_owner_build_abi', [u64(pairs), u8(text), slots]), BigInt(need), `build ${r}`)
  calls++
  if (room < need) {
    assert(slots.data.every(v => v === 9))
    shortTables++
    continue
  }
  assert.equal(slots.data.filter(v => v !== 0).length, map.size, `slots ${r}`)
  assert(slots.data.every(v => v <= n))
  for (let k = 0; k < 6; ++k) {
    let path = below(4) === 0 && dirs.length ? dirs[below(dirs.length)] : dirOf()
    if (below(2) === 0) path += '/' + dirOf()
    if (below(8) === 0) path = '/' + path
    if (below(8) === 0) path += '/'
    const [checks, entry] = owner(map, path)
    const got = call('lo_owner_find_abi', [u8(bytes(path)), u64(pairs), u8(text), u32(slots.data)])
    calls++
    assert.equal(got, BigInt(checks) << 32n | BigInt(entry), `find ${r} ${JSON.stringify(path)} ${JSON.stringify(dirs)}`)
    if (entry) owned++
    // A table build did not write: every slot past the packages, or a
    // text that ends before a directory. The answer is all ones, or the
    // model's when the lookup never meets the bad entry.
    if (n > 0 && below(3) === 0) {
      const bad = below(2) === 0 ? slots.data.map(() => n + 1 + below(3)) : slots.data
      const cut = bad === slots.data ? text.slice(0, below(text.length)) : text
      const again = call('lo_owner_find_abi', [u8(bytes(path)), u64(pairs), u8(cut), u32(bad)])
      calls++
      if (bad !== slots.data) assert.equal(again, MASK, `corrupt ${r}`)
      else assert(again === MASK || again === got, `cut ${r}`)
      if (again === MASK) broken++
    }
  }
}
assert(refused > 0 && owned > 0 && broken > 0 && shortTables > 0)
// No owner call stops: the third count is always 0.
console.log(calls, refused, 0, broken, owned, shortTables)
