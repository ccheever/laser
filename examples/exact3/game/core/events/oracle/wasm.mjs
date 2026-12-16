import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const {instance} = await WebAssembly.instantiate(readFileSync('events.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(110)
const mem = Buffer.from(k.memory.buffer)
const base = ret + 128
function loan(i, address, length) {
  const descriptor = ret + 32 + i*8
  mem.writeUInt32LE(address, descriptor)
  mem.writeUInt32LE(length, descriptor+4)
  return descriptor
}
let data = readFileSync('trace.bin')
let count = 0
while (data.length) {
  const [tick, fold, fault, q, cleared, taken, n, m] =
    Array.from({length:8}, (_,i) => Number(data.readBigUInt64LE(i*8)))
  const input = data.subarray(64,64+n)
  const expected = data.subarray(64+n,64+n+m)
  data = data.subarray(64+n+m)
  input.copy(mem,base)
  const rows = base + Math.ceil(n/8)*8
  const indices = rows + n*8 + 64
  const output = indices + n + 16
  assert.ok(output+4*n+64 < mem.length)
  assert.equal(k.laser_gc_input_admit(loan(0,base,n),BigInt(tick),fold,fault,q,BigInt(cleared),
    loan(1,rows,2*n+16),loan(2,indices,Math.floor(n/6)+2),loan(3,output,4*n+64),ret),0)
  assert.equal(mem.readUInt32LE(ret),0)
  assert.equal(mem.readUInt32LE(ret+8),m)
  assert.equal(mem.readUInt32LE(ret+12),taken)
  assert.ok(expected.equals(mem.subarray(output,output+m)), `admission ${count}`)
  count++
}
console.log(`matched ${count} Rust admissions`)

// The Rust topic, capsule and contact vectors through the same module.
const hex = (h) => Buffer.from(h, 'hex')
const BAD = 0xffffffff
function put(i, bytes, at) {
  bytes.copy(mem, at)
  return loan(i, at, bytes.length)
}
const src = base, side = base + 65536, out = base + 131072
function block(r) {
  return [mem.readUInt32LE(ret), mem.readUInt32LE(ret+4), mem.readUInt32LE(ret+8)]
}
// K's anchor rows live in module memory; their layout is the generated ABI's.
const layout = readFileSync('abi/events.rs', 'utf8')
function record(name) {
  const r = {size: Number(layout.match(new RegExp(`size_of::<${name}>\\(\\) == (\\d+)`))[1])}
  for (const [, field, at] of layout.matchAll(new RegExp(`offset_of!\\(${name}, (\\w+)\\) == (\\d+)`, 'g'))) r[field] = Number(at)
  return r
}
const held = record('GcEventsHeldRow')
const primaryAt = base + 196608, heldAt = base + 262144
function block4() {
  return [0, 4, 8, 12].map((i) => mem.readUInt32LE(ret+i))
}
function rowsRead(source, at) {
  assert.equal(k.laser_gc_events_rows_read(source, at, 1, 0, loan(1, primaryAt, 256), loan(2, heldAt, 256), ret), 0)
  return block4()
}
function rowsWrite(np, nh, mode) {
  assert.equal(k.laser_gc_events_rows_write(loan(0, primaryAt, np), np, loan(1, heldAt, nh), nh, mode, loan(2, out, 4096), ret), 0)
  const n = mem.readUInt32LE(ret)
  assert.notEqual(n, BAD)
  return Buffer.from(mem.subarray(out, out+n))
}
// A pointer sample as the held row K admits.
function sample(pointer, player, slot) {
  mem.fill(0, side, side + held.size)
  mem[side + held.player] = player
  mem.writeUInt32LE(slot, side + held.slot)
  for (const [field, at] of [['x', 0], ['y', 4], ['width', 8], ['height', 12], ['view', 16], ['phase', 20]]) {
    mem.writeUInt32LE(pointer.readUInt32LE(at), side + held[field])
  }
  mem[side + held.ray] = pointer[24]
  if (pointer[24]) {
    for (const [field, at] of [['ox', 25], ['oy', 29], ['oz', 33], ['dx', 37], ['dy', 41], ['dz', 45]]) {
      mem.writeUInt32LE(pointer.readUInt32LE(at), side + held[field])
    }
  }
}
let vectors = 0
for (const line of readFileSync('topics.log', 'utf8').split('\n')) {
  const m = line.match(/(VECTOR|SLOT|ANCHOR|TRIM|CAP) (.*)/)
  if (!m) continue
  const f = m[2].split(' ')
  if (m[1] === 'VECTOR') {
    assert.equal(k.laser_gc_development_topic_reserved(put(0, hex(f[1]), src), ret), 0)
    assert.equal(mem[ret], Number(f[0]), line)
  } else if (m[1] === 'CAP') {
    assert.equal(k.laser_gc_development_capsule_input(Number(f[1]), put(0, hex(f[0]), src), 1, ret), 0)
    assert.equal(mem.readUInt32LE(ret), Number(f[2]), line)
  } else if (m[1] === 'TRIM' || m[1] === 'ANCHOR') {
    const input = hex(f[0])
    const [status, at, np, nh] = rowsRead(put(0, input, src), 0)
    const want = m[1] === 'TRIM' ? hex(f[1]) : input
    if (m[1] === 'TRIM' || f[1] === 'true') {
      assert.equal(status, 0, line)
      assert.ok(want.equals(rowsWrite(np, nh, 0)), line)
    } else {
      assert.equal(status, Number(f[2]), line)
      assert.equal(np + nh, 0, line)
      if (Number(f[3]) !== BAD) assert.equal(at, Number(f[3]), line)
    }
  } else {
    const [a, b, player, slot, owned, seen, g, view, present, x] = f
    const want = hex(g)
    const [status, , np, nh] = rowsRead(put(0, hex(a), src), 0)
    assert.equal(status, 0, line)
    sample(hex(b), Number(player), Number(slot))
    assert.equal(k.laser_gc_events_rows_admit(loan(1, heldAt, nh+1), nh, loan(2, side, 1), owned === 'true' ? 1 : 0, ret), 0)
    const [admitted, shown, , count] = block4()
    assert.equal(admitted, 0, line)
    assert.equal(shown !== 0, seen === 'true', line)
    assert.ok(want.equals(rowsWrite(np, count, 0)), line)
    assert.equal(k.laser_gc_events_rows_find(loan(1, heldAt, count), count, Number(player), Number(view), Number(slot), ret), 0)
    const found = mem.readUInt32LE(ret)
    assert.equal(found !== BAD, present === 'true', line)
    if (found !== BAD) assert.equal(mem.readInt32LE(heldAt + found*held.size + held.ax), Number(x), line)
  }
  vectors++
}
assert.ok(vectors > 0)
console.log(`matched ${vectors} Rust topic, capsule and contact vectors`)

// Rust's holding and contact cancellations of each generated input.
data = readFileSync('snapshots.bin')
let snapshots = 0
while (data.length) {
  const tick = data.readBigUInt64LE(0)
  const slots = data[9] !== 0
  let p = 10
  const blobs = []
  for (let i = 0; i < 5; i++) {
    const n = data.readUInt32LE(p)
    blobs.push(data.subarray(p+4, p+4+n))
    p += 4+n
  }
  data = data.subarray(p+8)
  const [frame, holding, cancel, cancels] = blobs
  const rows = side, n = frame.length
  assert.ok(out + 7*n + 16 < mem.length && side + 8*n + 64 < out)
  assert.equal(k.laser_gc_sim_holding(put(0, frame, src), tick, loan(1, rows, 2*n+16), loan(2, out, 7*n+16), ret), 0)
  const got = mem.readUInt32LE(ret)
  assert.ok(holding.equals(mem.subarray(out, out+got)), `holding ${snapshots}`)
  if (slots) {
    const c = cancel.length
    assert.equal(k.laser_gc_sim_contact_cancellations(put(0, cancel, src), tick, loan(1, rows, 2*c+16), loan(2, out, 2*c+16), ret), 0)
    const m = mem.readUInt32LE(ret)
    assert.ok(cancels.equals(mem.subarray(out, out+m)), `cancellations ${snapshots}`)
  }
  snapshots++
}
assert.ok(snapshots > 0)
console.log(`matched ${snapshots} Rust snapshots`)
