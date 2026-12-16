// Replay the unit table load steps on wasm32: every K test, then seeded
// listings against an independent model of Rust toml_files (entries in
// BTreeSet order, the kind checks and the TOML filter), file_unit with the
// unit name rule of read_declarations, and the refusal messages. Exits
// nonzero on the first difference.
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
class Stopped extends Error {}

let seed = 0x5a17_c0de_2026_1216n
function next() {
  seed ^= seed << 13n; seed &= MASK
  seed ^= seed >> 7n
  seed ^= seed << 17n; seed &= MASK
  return seed
}
const below = n => Number(next() % BigInt(n))
const span = (start, count) => BigInt(start) << 32n | BigInt(count)

// Slices are {ptr, len} headers; the result goes to the last pointer.
function call(name, args, result = 'u64') {
  let at = base + 16
  const plan = []
  for (const a of args) {
    if (a && a.kind) {
      const width = { u8: 1, u32: 4, u64: 8 }[a.kind]
      plan.push([a, at])
      at += 8 + Math.ceil(a.data.length * width / 8) * 8 + 8
    }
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
  const values = args.map(a => (a && a.kind) ? plan.find(([x]) => x === a)[1] : a)
  const code = api['laser_' + name](...values, base)
  const out = Buffer.from(api.memory.buffer)
  if (code !== 0) {
    assert.equal(code, 4, name)
    assert.equal(out.readBigUInt64LE(base), 0x2121212121212121n, 'a stopped call writes no result')
    throw new Stopped(name)
  }
  for (const [a, p] of plan) {
    if (!a.edit) continue
    if (a.kind === 'u8') a.data = [...out.subarray(p + 8, p + 8 + a.data.length)]
    else if (a.kind === 'u32') a.data = a.data.map((_, i) => out.readUInt32LE(p + 8 + i * 4))
    else a.data = a.data.map((_, i) => out.readBigUInt64LE(p + 8 + i * 8))
  }
  return result === 'u32' ? out.readUInt32LE(base) : out.readBigUInt64LE(base)
}
const u8 = (data, edit = false) => ({ kind: 'u8', data, edit })
const u32 = (data, edit = false) => ({ kind: 'u32', data, edit })
const u64 = (data, edit = false) => ({ kind: 'u64', data, edit })
const bytes = s => [...Buffer.from(s, 'latin1')]
const cmp = (a, b) => Buffer.compare(Buffer.from(a, 'latin1'), Buffer.from(b, 'latin1'))

// The model of Rust toml_files' entries: the first component under dir/
// of each visible path, plus dir when visible, in BTreeSet order.
function entries(paths, dir) {
  const set = new Set()
  for (const p of paths) {
    if (p === dir) set.add(p)
    else if (p.startsWith(dir + '/')) set.add(dir + '/' + p.slice(dir.length + 1).split('/')[0])
  }
  return [...set].sort(cmp)
}
// The model of the kind checks: {refused: [code, index]} for the first
// refused entry, else {kept: indices of the TOML files}.
function keep(list, dir, kinds) {
  const kept = []
  for (let i = 0; i < list.length; ++i) {
    const kind = kinds[i], file = list[i]
    if (kind === 0) continue
    if (file === dir && kind !== 2) return { refused: [1, i] }
    const toml = file.endsWith('.toml')
    if (file !== dir && kind !== 1 && (toml || (dir === 'loop/tables/units' && kind === 2))) return { refused: [2, i] }
    if (toml) kept.push(i)
  }
  return { kept }
}
// The model of file_unit and the name rule.
function unit(path) {
  if (!path.startsWith('loop/tables/units/') || !path.endsWith('.toml')) return null
  const name = path.slice(18, -5)
  if (path.length < 23 || name.includes('/')) return null
  const ok = name !== 'all' && /^[a-z]/.test(name) && name.split('-').every(p => p.length > 0 && /^[a-z0-9]+$/.test(p))
  return ok ? name : null
}
const MESSAGES = [null, 'replace it with a declaration directory', 'replace the directory or link with a regular unit file',
  'choose a unit name matching [a-z][a-z0-9]*(-[a-z0-9]+)* other than all', 'disappeared']

let calls = 0, refused = 0, stops = 0, kept = 0, units = 0
assert.equal(call('lo_load_selftest', [], 'u32'), 0)
for (const name of ['entries', 'directories', 'keep', 'copied', 'unit', 'message', 'refusals', 'apart', 'edges']) {
  assert.equal(call('test_lo_load_' + name, [], 'u32') & 1, 1, name)
}
const DIRS = ['loop/tables/units', 'copied', 'loop/tables', 'loop']
const PIECES = ['a', 'b', 'all', 'A', '9', '-', '.toml', '/', 'x.toml', 'loop/tables/units', 'copied', '_', '.']
for (let r = 0; r < rounds; ++r) {
  // A listing of distinct paths, mostly under the declaration directories.
  const set = new Set()
  for (let n = below(12); n > 0; --n) {
    let p = below(5) === 0 ? '' : DIRS[below(DIRS.length)] + (below(8) === 0 ? '' : '/')
    for (let k = 1 + below(4); k > 0; --k) p += PIECES[below(PIECES.length)]
    if (below(3) === 0) p += '.toml'
    set.add(p)
  }
  const paths = [...set].sort(cmp)
  let text = []
  const w = [BigInt(paths.length)]
  for (const p of paths) {
    w.push(span(text.length, p.length))
    text.push(...bytes(p))
  }
  const dir = below(6) === 0 ? DIRS[below(DIRS.length)].slice(0, 1 + below(5)) : DIRS[below(DIRS.length)]
  // Sometimes break the listing: refusals name the first bad word.
  let broken = 0n
  if (below(6) === 0 && w.length > 1) {
    const i = below(w.length)
    w[i] = [MASK, span(below(text.length + 3), below(9)), w[Math.max(1, i - 1)], BigInt(paths.length + 1)][below(4)]
    broken = refusal(w, text)
    // A patch can leave a valid listing: read the paths back from it.
    if (broken === 0n) paths.splice(0, paths.length, ...w.slice(1).map(v => Buffer.from(text.slice(Number(v >> 32n), Number(v >> 32n) + Number(v & 0xffffffffn))).toString('latin1')))
  }
  const model = entries(paths, dir)
  const room = below(4) === 0 ? below(model.length + 1) : model.length + below(3)
  const list = u64(Array(room).fill(7n), true)
  const got = call('lo_load_entries_abi', [u64(w), u8(text), u8(bytes(dir)), list])
  calls++
  if (broken !== 0n) {
    refused++
    assert.equal(got, TOP | broken, `refusal ${r}`)
    assert(list.data.every(v => v === 7n))
    continue
  }
  // A short list returns a length that suffices and writes nothing.
  if (got > BigInt(room)) {
    assert(got >= BigInt(model.length) && got <= BigInt(paths.length), `short ${r}`)
    assert(list.data.every(v => v === 7n))
    continue
  }
  assert.equal(got, BigInt(model.length), `entries ${r} ${dir} ${JSON.stringify(paths)}`)
  const at = s => Buffer.from(text.slice(Number(s >> 32n), Number(s >> 32n) + Number(s & 0xffffffffn))).toString('latin1')
  assert.deepEqual(list.data.slice(0, model.length).map(at), model)
  // Kinds for the entries, then the kept files or the first refusal.
  const kinds = model.map(() => [0, 1, 1, 2, 3][below(5)])
  const keepModel = keep(model, dir, kinds)
  const slots = u32(Array(model.length + below(2)).fill(0xeeeeeeee), true)
  const k = call('lo_load_keep_abi', [u64(list.data.slice(0, model.length)), u8(text), u8(bytes(dir)), u8(kinds), slots])
  calls++
  if (keepModel.refused) {
    const [code, i] = keepModel.refused
    assert.equal(k, TOP | BigInt(code) << 32n | BigInt(i), `keep ${r}`)
    refused++
  } else {
    assert.equal(k, BigInt(keepModel.kept.length), `keep ${r}`)
    assert.deepEqual(slots.data.slice(0, keepModel.kept.length), keepModel.kept)
    kept += keepModel.kept.length
  }
  // An entry span outside the text: the first refusal by index, a kind
  // refusal before it or code 3 at it.
  if (model.length > 0 && below(4) === 0) {
    const i = below(model.length)
    const words = list.data.slice(0, model.length)
    words[i] = [span(text.length + 1, 0), span(below(text.length + 1), text.length + 1), MASK][below(3)]
    const before = keep(model.slice(0, i), dir, kinds.slice(0, i))
    const [code, at] = before.refused || [3, i]
    const got3 = call('lo_load_keep_abi', [u64(words), u8(text), u8(bytes(dir)), u8(kinds), u32(Array(model.length).fill(0), true)])
    calls++; refused++
    assert.equal(got3, TOP | BigInt(code) << 32n | BigInt(at), `keep span ${r}`)
  }
  // Short kinds or keep stop the call.
  if (model.length > 0) {
    try {
      call('lo_load_keep_abi', [u64(list.data.slice(0, model.length)), u8(text), u8(bytes(dir)), u8(kinds.slice(1)), u32(Array(model.length).fill(0), true)])
      assert.fail('short kinds')
    } catch (e) {
      if (!(e instanceof Stopped)) throw e
      stops++
    }
  }
  // Every entry and listed path through the unit rule and a message.
  for (const p of [...model, ...paths.slice(0, 3)]) {
    const name = unit(p)
    const u = call('lo_load_unit_abi', [u8(bytes(p))])
    calls++
    assert.equal(u, name === null ? 0xffffffffn : span(18, name.length), `unit ${p}`)
    if (name !== null) units++
    const code = below(6)
    const room = below(4) === 0 ? below(p.length + 60) : p.length + 80
    const dst = u8(Array(room).fill(0x21), true)
    const m = call('lo_load_message_abi', [code, u8(bytes(p)), dst], 'u32')
    calls++
    if (code === 0 || code === 5) {
      assert.equal(m, 0xffffffff)
      continue
    }
    const text = p + ': ' + MESSAGES[code]
    assert.equal(m, text.length)
    if (room < text.length) assert(dst.data.every(v => v === 0x21))
    else assert.equal(Buffer.from(dst.data.slice(0, text.length)).toString('latin1'), text)
  }
}
// Limits: a listing of exactly 0xfffff paths loads and one more is
// refused; a file name of 0xffff bytes is written and one more is not.
for (const count of [0xfffff, 0x100000]) {
  const w = [BigInt(count)]
  const text = Buffer.alloc(7 * count)
  for (let i = 0; i < count; ++i) {
    text.write('p' + i.toString(16).padStart(6, '0'), 7 * i, 'latin1')
    w.push(span(7 * i, 7))
  }
  const got = call('lo_load_entries_abi', [u64(w), u8(text), u8(bytes('zz')), u64([], true)])
  calls++
  assert.equal(got, count === 0xfffff ? 0n : TOP | 1n, `count ${count}`)
  if (got !== 0n) refused++
}
for (const length of [0xffff, 0x10000]) {
  const file = Buffer.alloc(length, 0x61)
  const m = call('lo_load_message_abi', [4, u8(file), u8([], true)], 'u32')
  calls++
  assert.equal(m, length === 0xffff ? length + 2 + 'disappeared'.length : 0xffffffff, `message ${length}`)
}
assert(refused > 0 && kept > 0 && units > 0 && stops > 0)
console.log(calls, refused, stops, kept, units)

// The first refused listing word, one-based.
function refusal(w, text) {
  if (w.length < 1 || w[0] > 0xfffffn || w[0] + 1n !== BigInt(w.length)) return 1n
  const fits = s => Number(s >> 32n) <= text.length && Number(s & 0xffffffffn) <= text.length - Number(s >> 32n)
  const at = s => Buffer.from(text.slice(Number(s >> 32n), Number(s >> 32n) + Number(s & 0xffffffffn)))
  for (let i = 1; i < w.length; ++i) {
    if (!fits(w[i])) return BigInt(i + 1)
    if (i > 1 && Buffer.compare(at(w[i - 1]), at(w[i])) !== -1) return BigInt(i + 1)
  }
  return 0n
}
