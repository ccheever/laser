// Replay shared/shell_steps.lsrk on wasm32: every K test, then seeded
// command lines against a model of shlex 2.0.1 (bytes::Shlex, split) and
// of evidence::steps, written from their Rust. Buffers are sometimes
// short: the call must then answer TOP|LONG exactly when what it would
// write exceeds one of them. Calls at the size limits must stop.
//
//   node steps.js corpus N            the first N seeded lines, in hex
//   node steps.js WASM ROUNDS [RUST]  the replay; RUST is steps_ref's
//                                     answers to the corpus, which the
//                                     model must match line for line
//
// Prints: calls refused stopped refusals shorts nested rust_lines.
// Exits nonzero on the first difference.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const MASK = 0xffffffffffffffffn
const TOP = 0x8000000000000000n
const LONG = 0x4000000000000000n

let seed = 0x5be11_57e9_2026_1216n
function next() {
  seed ^= seed << 13n; seed &= MASK
  seed ^= seed >> 7n
  seed ^= seed << 17n; seed &= MASK
  return seed
}
const below = n => Number(next() % BigInt(n))
const pick = xs => xs[below(xs.length)]

// The lines: words, separators, quoting, comments and nested sh -c
// scripts, sometimes with a malformed tail. All are UTF-8, as steps takes
// a &str.
const ATOMS = ['cargo', 'test', 'build', 'bun', 'x', 'tail', 'true', 'env', 'env', 'sh', 'sh', '-c', '-c', 'A=1', 'B_2=x', '_X=', '9A=1', '=x',
  'A-B=1', 'a=b=c', 'CARGO_BUILD_JOBS=2', 'CARGO_INCREMENTAL=0', '--manifest-path', 'game/Cargo.toml', 'é', '#c', 'a#b', 'ü=1', 'Z9_=é']
const SEPS = ['&&', '&&', '||', '|', ';', ';', '&', '&&&', '&&&&', 'a&&b', 'a;b', 'x|y', '||&&', '&&;']
const QUOTED = ["''", '""', "'a b'", '"a b"', 'a\\ b', '\\"', '"\\$x\\`\\\\\\q\\é"', "'#'", '"x\\\ny"', 'a\\\nb', '"a&&b"', "'&&'", '\\#x',
  '"\'"', "'\"'", '\\\\', '"a\\"b"', 'x\'y z\'w', '\\&&', '\\;', '"#"x']
const SPACE = [' ', ' ', ' ', '  ', '\t', '\n', ' \\\n ', '\r', ' #note\n', '\n#\n']
const TAILS = ["'open", '"open', '\\', '"a\\', "x 'a b", '"\\']
function quote(s) {
  const r = below(3)
  if (r === 0 && !s.includes("'")) return "'" + s + "'"
  if (r === 1) return '"' + s.replace(/[\\"$`]/g, '\\$&') + '"'
  return s.replace(/[^A-Za-z0-9_=\-]/g, c => c === '\n' ? "'\n'" : '\\' + c)
}
function line(depth) {
  const parts = []
  const n = below(8)
  for (let i = 0; i < n; ++i) {
    const r = below(16)
    if (r < 6) parts.push(pick(ATOMS))
    else if (r < 9) parts.push(pick(SEPS))
    else if (r < 12) parts.push(pick(QUOTED))
    else if (r < 14 && depth > 0) {
      // Mostly a step of its own, so the script is read.
      const pre = [['env'], ['A=1'], ['env', 'B=2', 'C=3'], []][below(4)]
      if (parts.length && below(4)) parts.push(pick(SEPS.slice(0, 6)))
      parts.push(...pre, 'sh', '-c', quote(line(depth - 1)))
      if (below(4)) parts.push(pick(SEPS.slice(0, 6)))
    } else parts.push(pick(ATOMS) + pick(QUOTED))
  }
  let s = parts.map((p, i) => (i ? pick(SPACE) : '') + p).join('')
  if (below(3) === 0) s = pick(SPACE) + s
  if (below(12) === 0) s += pick(SPACE) + pick(TAILS)
  if (below(24) === 0) s = Array.from({ length: below(16) }, () => pick([..."ab '\"\\#&|;\n\t=-"])).join('')
  return s
}

// shlex 2.0.1 bytes::Shlex, step for step: the words it yields, whether it
// stopped on an error, and the bytes it wrote including the failing word's.
function shlex(b) {
  let i = 0
  const next = () => i < b.length ? b[i++] : null
  const space = c => c === 32 || c === 9 || c === 10
  const words = []
  let written = 0
  for (;;) {
    let ch = next()
    if (ch === null) return { words, error: false, written }
    for (;;) {
      if (ch === 35) {
        let c2
        while ((c2 = next()) !== null) if (c2 === 10) break
      } else if (!space(ch)) break
      ch = next()
      if (ch === null) return { words, error: false, written }
    }
    const result = []
    const fail = () => ({ words, error: true, written: written + result.length })
    for (;;) {
      if (ch === 34) {
        for (;;) {
          const c2 = next()
          if (c2 === null) return fail()
          if (c2 === 92) {
            const c3 = next()
            if (c3 === null) return fail()
            if (c3 === 36 || c3 === 96 || c3 === 34 || c3 === 92) result.push(c3)
            else if (c3 !== 10) result.push(92, c3)
          } else if (c2 === 34) break
          else result.push(c2)
        }
      } else if (ch === 39) {
        for (;;) {
          const c2 = next()
          if (c2 === null) return fail()
          if (c2 === 39) break
          result.push(c2)
        }
      } else if (ch === 92) {
        const c2 = next()
        if (c2 === null) return fail()
        if (c2 !== 10) result.push(c2)
      } else if (space(ch)) break
      else result.push(ch)
      const c2 = next()
      if (c2 === null) break
      ch = c2
    }
    words.push(result)
    written += result.length
  }
}

// str::replace("&&", " && ").
function spaced(b) {
  const out = []
  for (let i = 0; i < b.length; ++i) {
    if (b[i] === 38 && b[i + 1] === 38) { out.push(32, 38, 38, 32); ++i } else out.push(b[i])
  }
  return out
}

const same = (w, s) => Buffer.from(w).equals(Buffer.from(s))
const SEPARATOR = { '&&': 1, '||': 2, ';': 3, '|': 4 }
const separator = w => SEPARATOR[Buffer.from(w).toString('latin1')] || 0
const assignment = w => {
  const at = w.indexOf(61)
  return at > 0 && /^[A-Za-z_][A-Za-z0-9_]*$/.test(Buffer.from(w.slice(0, at)).toString('latin1'))
}

// evidence::steps, recursing as the Rust does, with what the K call writes
// on the way: text bytes, list words and the highest work word, in the
// order K writes them. steps is null when Rust returns None.
function steps(line) {
  const use = { text: line.length, list: 0, work: 4, nested: false }
  function level(b, base, prefix) {
    const sp = shlex(spaced(b))
    use.text += sp.written
    const wb = base + 4 + prefix.length
    use.work = Math.max(use.work, wb + sp.words.length)
    if (sp.error) return null
    const words = sp.words
    const out = []
    let joined = 0, start = 0
    for (let end = 0; end <= words.length; ++end) {
      const sep = end < words.length ? separator(words[end]) : 0
      if (end < words.length && !sep) continue
      let rest = words.slice(start, end)
      if (rest.length && same(rest[0], 'env')) rest = rest.slice(1)
      let k = 0
      while (k < rest.length && assignment(rest[k])) ++k
      const own = rest.slice(0, k)
      rest = rest.slice(k)
      if (rest.length === 3 && same(rest[0], 'sh') && same(rest[1], '-c')) {
        use.nested = true
        const nb = wb + words.length
        use.work = Math.max(use.work, nb + 4 + prefix.length + own.length)
        const inner = level(rest[2], nb, [...prefix, ...own])
        if (inner === null) return null
        inner[0].joined = joined
        out.push(...inner)
      } else {
        use.list += 1 + prefix.length + own.length + rest.length
        out.push({ joined, assignments: [...prefix, ...own], words: rest })
      }
      joined = sep
      start = end + 1
    }
    return out
  }
  return { steps: level(line, 0, []), use }
}

if (process.argv[2] === 'corpus') {
  const n = Number(process.argv[3])
  for (let r = 0; r < n; ++r) console.log(Buffer.from(line(3)).toString('hex'))
  process.exit(0)
}

const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const rounds = Number(process.argv[3] || 20000)
const rust = process.argv[4] ? fs.readFileSync(process.argv[4], 'utf8').trim().split('\n').map(l => JSON.parse(l)) : []
const api = new WebAssembly.Instance(mod).exports
const base = api.memory.grow(1) * 65536

// Slices are {ptr, len} headers and scalars pass in place; the result goes
// to the last pointer.
function call(name, args) {
  let at = base + 16
  const plan = []
  for (const a of args) {
    const width = { u8: 1, u64: 8 }[a.kind]
    plan.push([a, at, width])
    at += 8 + Math.ceil(a.data.length * width / 8) * 8 + 8
  }
  const extra = at - api.memory.buffer.byteLength
  if (extra > 0) api.memory.grow(Math.ceil(extra / 65536))
  const b = Buffer.from(api.memory.buffer)
  b.fill(0x21, base, at)
  for (const [a, p, w] of plan) {
    b.writeUInt32LE(p + 8, p)
    b.writeUInt32LE(a.data.length, p + 4)
    a.data.forEach((v, i) => w === 1 ? b.writeUInt8(v, p + 8 + i) : b.writeBigUInt64LE(v, p + 8 + i * 8))
  }
  const code = api['laser_' + name](...plan.map(([, p]) => p), base)
  assert.equal(code, 0, name)
  const out = Buffer.from(api.memory.buffer)
  for (const [a, p, w] of plan) {
    if (a.edit) a.data = a.data.map((_, i) => w === 1 ? out.readUInt8(p + 8 + i) : out.readBigUInt64LE(p + 8 + i * 8))
  }
  return out.readBigUInt64LE(base)
}
const arr = (kind, data, edit = false) => ({ kind, data, edit })
const word = (text, s) => {
  const start = Number(s >> 32n), count = Number(s & 0xffffffffn)
  assert(start + count <= text.length, 'a span stays in text')
  return text.slice(start, start + count)
}

for (const name of ['split_words', 'split_refusals', 'nested', 'edges']) {
  assert.equal(api['laser_test_lo_steps_' + name](base), 0, name)
  assert.equal(Buffer.from(api.memory.buffer).readUInt8(base) & 1, 1, name)
}

// The size preconditions, at and just below each limit. The headers
// claim the length; the calls below a limit touch only the first cells,
// which lie in memory, and a call at a limit stops before writing any.
function limit(name, lens) {
  const b = Buffer.from(api.memory.buffer)
  b.fill(0x21, base, base + 4096)
  b.write('ab', base + 256)
  b.writeUInt32LE(base + 256, base + 16)
  b.writeUInt32LE(2, base + 20)
  lens.forEach((len, i) => {
    b.writeUInt32LE(base + 1024 * (i + 1), base + 48 + 32 * i)
    b.writeUInt32LE(len, base + 52 + 32 * i)
  })
  const code = api['laser_' + name](base + 16, ...lens.map((_, i) => base + 48 + 32 * i), base)
  const o = Buffer.from(api.memory.buffer)
  const untouched = lens.every((_, i) => o.readBigUInt64LE(base + 1024 * (i + 1)) === 0x2121212121212121n)
  return { code, result: o.readBigUInt64LE(base), untouched }
}
const LIMITS = [['lo_steps_abi', [0x40000000, 8, 8], 0], ['lo_steps_abi', [64, 0x1000000, 8], 1], ['lo_steps_abi', [64, 8, 0x40000000], 2],
  ['lo_shlex_split_abi', [0x40000000, 8], 0]]
let stopped = 0
for (const [name, lens, k] of LIMITS) {
  const at = limit(name, lens)
  assert.deepEqual(at, { code: 4, result: 0x2121212121212121n, untouched: true }, `${name} stops at limit ${k}`)
  stopped++
  const below = lens.slice()
  below[k] -= 1
  const under = limit(name, below)
  assert.equal(under.code, 0, `${name} runs below limit ${k}`)
  // "ab" is one step of one word, and one word.
  assert.equal(under.result, 1n, `${name} below limit ${k}`)
}

const hex = h => [...Buffer.from(h, 'hex')]
const JOINED = { '2626': 1, '7c7c': 2, '3b': 3, '7c': 4 }
// Every line comes first, so the first N are the corpus whatever the
// buffers draw.
const lines = Array.from({ length: rounds }, () => [...Buffer.from(line(3))])
let calls = 2 * LIMITS.length, refusals = 0, shorts = 0, nested = 0
for (let r = 0; r < rounds; ++r) {
  const b = lines[r]
  const n = b.length
  const want = shlex(b)
  const model = steps(b)
  if (r < rust.length) {
    // The model against the Rust itself.
    const ref = rust[r]
    assert.deepEqual(want.error ? null : want.words, ref.split && ref.split.map(hex), `split ${r}`)
    assert.deepEqual(want.words, ref.iter.map(hex), `Shlex ${r}`)
    const mine = model.steps && model.steps.map(s => [s.joined, s.assignments, s.words])
    assert.deepEqual(mine, ref.steps && ref.steps.map(([j, a, w]) => [j === null ? 0 : JOINED[j], a.map(hex), w.map(hex)]), `steps ${r}`)
  }
  if (model.use.nested) nested++

  // shlex::split, with room or now and then short of it.
  const needText = n + want.written, needWords = want.words.length
  let tcap = 2 * n + below(4), wcap = (n >> 1) + 1 + below(2)
  if (below(6) === 0) { tcap = below(needText + 2); wcap = below(needWords + 2) }
  const text = arr('u8', Array(tcap).fill(9), true), words = arr('u64', Array(wcap).fill(7n), true)
  const got = call('lo_shlex_split_abi', [arr('u8', b), text, words])
  calls++
  if (needText > tcap || needWords > wcap) {
    assert.equal(got, TOP | LONG, `split short ${r}`)
    shorts++
  } else {
    assert.equal(got, (want.error ? TOP : 0n) | BigInt(needWords), `split ${r} ${JSON.stringify(Buffer.from(b).toString())}`)
    assert.deepEqual(text.data.slice(0, n), b, 'the line is copied first')
    assert.deepEqual(words.data.slice(0, needWords).map(s => word(text.data, s)), want.words, `split words ${r}`)
    assert(words.data.slice(needWords).every(x => x === 7n))
    if (want.error) refusals++
  }

  // evidence::steps, with room or short by a word or more in one buffer.
  const need = model.use
  const caps = [need.text + below(3), need.list + below(3), need.work + below(3)]
  if (below(5) === 0) { const k = below(3); caps[k] = below([need.text, need.list, need.work][k] + 1) }
  const t2 = arr('u8', Array(caps[0]).fill(9), true), list = arr('u64', Array(caps[1]).fill(7n), true), work = arr('u64', Array(caps[2]).fill(7n), true)
  const got2 = call('lo_steps_abi', [arr('u8', b), t2, list, work])
  calls++
  if (need.text > caps[0] || need.list > caps[1] || need.work > caps[2]) {
    assert.equal(got2, TOP | LONG, `steps short ${r}`)
    shorts++
  } else if (model.steps === null) {
    assert.equal(got2, TOP, `steps refused ${r} ${JSON.stringify(Buffer.from(b).toString())}`)
    refusals++
  } else {
    assert.equal(got2, BigInt(model.steps.length), `steps ${r} ${JSON.stringify(Buffer.from(b).toString())}`)
    assert.deepEqual(t2.data.slice(0, n), b, 'the line is copied first')
    let at = 0
    for (const s of model.steps) {
      const head = list.data[at]
      const na = Number(head >> 8n & 0xffffffn), nw = Number(head >> 32n)
      assert.equal(Number(head & 0xffn), s.joined, `joined ${r}`)
      assert.deepEqual(list.data.slice(at + 1, at + 1 + na).map(x => word(t2.data, x)), s.assignments, `assignments ${r}`)
      assert.deepEqual(list.data.slice(at + 1 + na, at + 1 + na + nw).map(x => word(t2.data, x)), s.words, `words ${r}`)
      at += 1 + na + nw
    }
    assert.equal(at, need.list)
    assert(list.data.slice(at).every(x => x === 7n))
  }
}
assert(refusals > 0 && shorts > 0 && nested > 0 && rust.length <= rounds)
console.log(calls, 0, stopped, refusals, shorts, nested, Math.min(rust.length, rounds))
