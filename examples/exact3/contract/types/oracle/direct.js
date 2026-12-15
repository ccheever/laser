// Exercise the joined Wasm exports without the Rust adapter or K test module.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const [file, prefix, vectors] = process.argv.slice(2)
const instance = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(file))).exports
const api = {...instance}
const [variant, ...overrides] = process.argv.slice(5)
if (variant) {
  assert.ok(overrides.length)
  for (const name of overrides) {
    const original = 'laser_' + name
    const changed = 'laser_' + variant + name
    assert.equal(typeof api[original], 'function')
    assert.equal(typeof api[changed], 'function')
    assert.equal(api[original].length, api[changed].length)
    api[original] = api[changed]
  }
}
const base = api.memory.grow(1) * 65536
const mem = Buffer.from(api.memory.buffer)
const word = base + 120
const rows = fs.readFileSync(vectors, 'utf8').trimEnd().split('\n')
const tested = new Set()
function bytes(text) {
  assert.match(text, /^(?:[a-f0-9]{2})*$/)
  return Buffer.from(text, 'hex')
}
function replay(line, i) {
  const fields = line.split('\t')
  assert.equal(fields.length, 8)
  const [op, p, a, b, c, d, status, out] = fields
  const code = Number(status)
  const label = op + ' vector ' + (i + 1)
  assert.ok(out.endsWith('!'))
  const expected = bytes(out.slice(0, -1))
  const input = [p, a, b, c, d].map(bytes)
  let next = base + 128
  let desc = base
  function lend(buf, stride = 1) {
    assert.equal(buf.length % stride, 0)
    assert.ok(desc < word && next + buf.length <= mem.length, label)
    const slot = desc
    mem.writeUInt32LE(next, desc)
    mem.writeUInt32LE(buf.length / stride, desc + 4)
    buf.copy(mem, next)
    next += Math.ceil(buf.length / 8) * 8
    desc += 8
    return slot
  }
  const ptr = slot => mem.readUInt32LE(slot)
  const u32 = j => input[0].readUInt32LE(j * 4)
  const args = input.map((buf, j) => lend(buf, j === 0 ? 4 : 1))
  const [P, A, B] = args
  const dest = lend(Buffer.alloc((prefix === 'collections' || prefix === 'data') ? 2048 : 1024, 0xa5))
  const scratch = (n = 128, stride = 4) => lend(Buffer.alloc(n * stride), stride)
  const result = (slot, size) => mem.subarray(ptr(slot), ptr(slot) + size)
  function call(name, ...params) {
    const key = 'laser_ct_' + prefix + '_' + name
    const f = api[key]
    assert.ok(f && f.length === params.length + 1, label)
    tested.add(name)
    mem.fill(0xa5, word, word + 8)
    assert.equal(f(...params, word), 0, label)
    return mem.readUInt32LE(word)
  }
  const high = () => mem.readUInt32LE(word + 4)
  function packed(n) {
    assert.equal(high(), code, label)
    assert.equal(n, expected.length, label)
    assert.deepEqual(result(dest, n), expected, label)
  }
  function algebra() {
    const z = scratch()
    switch (op) {
      case 'measure':
        assert.equal(call(op, P, z), code, label)
        assert.deepEqual(result(z, u32(0) * 4), expected, label)
        return
      case 'maximum':
      case 'length':
      case 'combine': {
        const vals = op === 'length' ? [P, A, scratch(64, 8)] :
          op === 'maximum' ? [P] : [0, 1, 2, 3, 4].map(u32)
        assert.equal(call(op, ...vals), expected.readUInt32LE(), label)
        assert.equal(high(), code, label)
        return
      }
      case 'cycles': return packed(call(op, P, A, z, dest))
      case 'display':
        assert.deepEqual(result(dest, call(op, P, A, z, dest)), expected, label)
        return
      case 'roster':
        assert.equal(call(op, lend(input[0].subarray(4), 4), u32(0), A, B), code, label)
        return
      case 'unify': {
        const n = call(op, lend(input[0].subarray(4), 4), u32(0), A, z)
        assert.equal(n * 4, expected.length, label)
        const got = result(z, expected.length)
        for (let at = 0; at < got.length; at += 16) {
          const token = (buf, pool) => {
            const start = buf.readUInt32LE(at + 8)
            const end = start + buf.readUInt32LE(at + 12)
            assert.ok(end <= pool.length, label)
            return [buf.readUInt32LE(at), buf.readUInt32LE(at + 4), pool.subarray(start, end)]
          }
          assert.deepEqual(token(got, input[1]), token(expected, input[2]), label)
        }
        return
      }
      case 'mark': {
        const key = lend(input[0].subarray(0, 16), 4)
        const used = input[0].length / 4 - 4
        input[0].copy(mem, ptr(z), 16)
        assert.equal(call(op, key, used, 0, z), code, label)
        const size = call(op, key, used, 1, z)
        assert.deepEqual(result(z, size * 4), expected, label)
        assert.equal(call(op, key, size, 0, z), 1, label)
        return
      }
      case 'plan': {
        const count = call(op, P, z)
        assert.deepEqual(result(z, count * 4), expected, label)
        assert.equal(call(op, P, scratch(count - 1)), 0xffffffff, label)
        return
      }
      case 'finite': return assert.equal(call('accept', P), code, label)
      case 'admit': {
        const reply = Buffer.from(input[0].subarray(0, 44))
        assert.equal(call('accept', lend(reply, 4)), 2, label)
        reply.writeUInt32LE(1, 28)
        reply.writeUInt32LE(u32(11), 32)
        const value = call('accept', lend(reply, 4))
        assert.equal(value === 16 ? u32(11) : value, code, label)
        return
      }
      case 'op': return assert.equal(Number(call(op, A) !== 0), code, label)
      default: return packed(call(op, ...args, dest))
    }
  }
  function regular() {
    if (api['laser_ct_' + prefix + '_' + op].length === 8) args.push(scratch(4096))
    const play = prefix === 'calls' && op === 'play'
    if (play || (prefix === 'checks' && (op === 'command' || op === 'attr'))) {
      // Start with no inference answers, just as the Rust adapter does.
      const data = result(P, input[0].length)
      const offset = i => (play ? 5 + 9 * i : 13 + 16 * i) * 4
      const replies = u32(play ? 0 : 1)
      for (let j = 0; j < replies; j++) data.writeUInt32LE(0xffffffff, offset(j))
      for (;;) {
        const n = call(op, ...args, dest)
        const answer = high()
        if (answer < 0x80000000) {
          packed(n)
          break
        }
        const j = answer & 0x7fffffff
        assert.ok(j < replies, label)
        const at = offset(j)
        assert.equal(data.readUInt32LE(at), 0xffffffff, label)
        const tag = input[0].readUInt32LE(at)
        assert.notEqual(tag, 0xffffffff, label)
        data.writeUInt32LE(tag, at)
      }
      input[0].copy(data)
    }
    const count = call(op, ...args, dest)
    if (prefix !== 'ev') return packed(count)
    const id = high()
    // Event names are interned. Resolve IDs through the joined K roster.
    const term = index => Buffer.from(result(dest, call('term', index, 0, dest)))
    if (op === 'record' || (op === 'handler' && u32(0) === 1)) {
      assert.deepEqual(result(dest, count), expected, label)
      assert.deepEqual(term(id), expected, label)
    } else if (op === 'handler' && u32(0) === 4 && code !== 0) {
      assert.equal(count, 0, label)
      assert.deepEqual(Buffer.concat([term(id & 65535), Buffer.from(' '), term(id >>> 16)]), expected, label)
    } else packed(count)
  }
  if (prefix === 'ag') algebra()
  else regular()
  input.forEach((buf, j) => assert.deepEqual(result(args[j], buf.length), buf, label))
}
rows.forEach(replay)
console.log(JSON.stringify({vectors: rows.length, operations: [...tested].sort()}))
