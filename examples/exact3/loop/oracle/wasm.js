// Feed the production wasm ABI directly. Parse integer tokens before JS can
// round a binary64 payload, a limit or a packed offset.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(mod).length, 0)
const port = new WebAssembly.Instance(mod).exports
const base = port.memory.grow(1) * 65536
let offset
let bytes = Buffer.from(port.memory.buffer)

function alloc(n) {
  const pos = offset
  offset += 8 * Math.ceil(n / 8)
  if (offset > bytes.length) {
    port.memory.grow(Math.ceil((offset - bytes.length) / 65536))
    bytes = Buffer.from(port.memory.buffer)
  }
  return pos
}

function slice(data, size) {
  const descriptor = alloc(8)
  const p = alloc(size * data.length)
  bytes.writeUInt32LE(p, descriptor)
  bytes.writeUInt32LE(data.length, descriptor + 4)
  for (let i = 0; i < data.length; i++) {
    if (size === 8) bytes.writeBigUInt64LE(data[i], p + i*8)
    else bytes.writeUIntLE(Number(data[i]), p + i*size, size)
  }
  return descriptor
}

const text = s => slice(Buffer.from(s), 1)
const word = (descriptor, i=0) => bytes.readBigUInt64LE(bytes.readUInt32LE(descriptor) + i*8)
function call(name, size, ...args) {
  const result = alloc(8)
  bytes.fill(255, result, result+8)
  const code = port['laser_lo_schedule_' + name](...args, result)
  assert.equal(code, 0, name)
  if (size === 8) return bytes.readBigUInt64LE(result)
  return BigInt(bytes.readUIntLE(result, size))
}

function compare([kind, rows, names, s, ...rest]) {
  offset = base
  if (kind === 'defaults') {
    const d = slice(Array(9).fill(77n), 8)
    assert.equal(call('defaults', 4, d), 9n)
    assert.deepEqual(rows.map((_, i) => word(d,i)), rows)
    const n = Buffer.byteLength(names)
    const dst = slice(Buffer.alloc(n), 1)
    assert.equal(call('early_name', 4, dst), BigInt(n))
    const p = bytes.readUInt32LE(dst)
    assert.equal(bytes.toString('utf8', p, p+n), names)
    const small = slice(Buffer.alloc(n-1), 1)
    assert.equal(call('early_name', 4, small), BigInt(n))
    assert.equal(bytes[bytes.readUInt32LE(small)], 0)
    return
  }
  const input = [slice(rows,8), slice(names,8), text(s)]
  if (kind === 'scan') {
    const [pending, active, extra, probes, selected, credit, remaining, status, checked, requested] = rest
    const a = slice(active,4)
    assert.equal(call('probes', 8, ...input, pending.length, a, extra), requested)
    const progress = slice([9n,9n,9n], 8)
    assert.equal(call('next', 4, ...input, slice(pending,4), a, credit, extra, checked, progress), selected)
    assert.deepEqual([word(progress),word(progress,1),word(progress,2)], [probes, remaining, status])
  } else if (kind === 'resource') {
    const [name, limit, slots, reserved] = rest
    const n = text(name)
    const d = slice([77n],8)
    assert.equal(call('limit', 1, rows[4], rows[5], rows[6], n, d), BigInt(limit !== null))
    assert.equal(word(d), limit ?? 77n)
    assert.equal(call('slots', 8, rows[3], n), slots)
    const r = slice([77n],8)
    assert.equal(call('reserved', 1, ...input, 0, r), BigInt(reserved !== null))
    assert.equal(word(r), reserved ?? 77n)
  } else {
    assert.equal(kind, 'deps')
    const missing = !Array.isArray(rest[0])
    const expected = missing ? rest[0].prefix : rest[0].flat()
    const dst = slice(Array(names.length).fill(0xffffffffn),4)
    const result = call('dependencies', 8, ...input, dst)
    assert.equal(result, BigInt(expected.length) + (missing ? 0x100000000n : 0n))
    for (let i = 0; i < expected.length; i++)
      assert.equal(BigInt(bytes.readUInt32LE(bytes.readUInt32LE(dst) + i*4)), expected[i])
    if (expected.length) {
      bytes.writeUInt32LE(expected.length-1, dst+4)
      assert.equal(call('dependencies', 8, ...input, dst), 0x200000000n+BigInt(expected.length-1))
    }
  }
}

// Short outputs violate the private ABI contract before the first store.
offset = base
const ret = alloc(8)
const empty = slice([],8)
const one = slice([0n, 0n, 0n, 1n, 2n, 4n, 4n, 0n, 0n],8)
const short = slice(Array(8).fill(17n),8)
const progress = slice([17n, 17n],8)
assert.equal(port.laser_lo_schedule_defaults(short,ret),4)
assert.equal(word(short),17n)
assert.equal(port.laser_lo_schedule_limit(2n,4n,4n,text("x"),empty,ret),4)
assert.equal(port.laser_lo_schedule_reserved(one,empty,empty,0,empty,ret),4)
assert.equal(port.laser_lo_schedule_next(one,empty,empty,empty,empty,1n,false,true,progress,ret),4)
assert.equal(word(progress),17n)

let count = 0
for (const path of process.argv.slice(3)) {
  for (const line of fs.readFileSync(path, 'utf8').trim().split('\n')) {
    const [, row] = JSON.parse(line, (key, value, context) =>
      typeof value === 'number' ? BigInt(context.source) : value)
    try { compare(row) } catch (e) { console.error(line); throw e }
    count++
  }
}
assert(count > 0)
console.log(count)
