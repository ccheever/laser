import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const name = process.argv[2]
const tests = [...readFileSync(name + '_test.lsrk', 'utf8').matchAll(/^pub fn (test_\w+)\(\) -> bool:/gm)]
assert.ok(tests.length)
const { instance } = await WebAssembly.instantiate(readFileSync(name + '.wasm'))
const k = instance.exports
const ret = k.memory.grow(1) * 65536
for (const [, test] of tests) {
  new DataView(k.memory.buffer).setUint8(ret, 0)
  assert.equal(k['laser_' + test](ret), 0, test)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1, test)
}
console.log(name, 'Wasm passed', tests.length, 'imported tests')

if (name === 'arguments') {
  const values = readFileSync(new URL('../oracle/base/arguments.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 192)
  for (let offset = 0; offset < values.length; offset += 48) {
    const view = new DataView(k.memory.buffer)
    view.setUint32(ret + 8, ret + 16, true)
    view.setUint32(ret + 12, 48, true)
    new Uint8Array(k.memory.buffer, ret + 16, 48 * 8).fill(0xff)
    assert.equal(k.laser_gc_args_trace(values[offset + 1], ret + 8, ret), 0)
    assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
    assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 48)], values.slice(offset, offset + 48))
  }
  console.log('Wasm matched', values.length, 'Rust argument observations')
}

if (name === 'equality') {
  const cases = readFileSync(new URL('../oracle/base/compare.txt', import.meta.url), 'utf8')
    .trim().split('\n')
  assert.equal(cases.length, 378)
  for (const line of cases) {
    const [kind, a, b, armed, answer] = line.split(' ')
    const view = new DataView(k.memory.buffer)
    view.setUint32(ret, 0xffffffff, true)
    assert.equal(k.laser_gc_eq_trace(+kind, BigInt(a), BigInt(b), +armed, ret), 0)
    assert.equal(view.getUint32(ret, true), +answer, line)
  }
  console.log('Wasm matched', cases.length, 'Rust comparison and retry cases')
}

if (name === 'boxes') {
  const cases = readFileSync(new URL('../oracle/base/boxes.txt', import.meta.url), 'utf8')
    .trim().split('\n')
  assert.equal(cases.length, 29)
  for (const line of cases) {
    const [kind, n, serial, answer] = line.split(' ')
    new DataView(k.memory.buffer).setBigUint64(ret, 0n, true)
    assert.equal(k.laser_gc_box_trace(+kind, +n, +serial, ret), 0)
    assert.equal(new DataView(k.memory.buffer).getBigUint64(ret, true), BigInt(answer), line)
  }
  console.log('Wasm matched', cases.length, 'Rust clone and cleanup histories')
}

if (name === 'payload') {
  const values = readFileSync(new URL('../oracle/base/payload.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(Number)
  assert.equal(values.length, 160)
  for (const [i, seed] of [0, 1, 128, 255].entries()) {
    const view = new DataView(k.memory.buffer)
    view.setUint32(ret + 8, ret + 16, true)
    view.setUint32(ret + 12, 40, true)
    new Uint8Array(k.memory.buffer, ret + 16, 40).fill(0xff)
    assert.equal(k.laser_gc_payload_trace(seed, ret + 8, ret), 0)
    assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
    assert.deepEqual([...new Uint8Array(k.memory.buffer, ret + 16, 40)], values.slice(i * 40, i * 40 + 40))
  }
  console.log('Wasm matched', values.length, 'Rust resource observations')
}

if (name === 'declaration') {
  const values = readFileSync(new URL('../oracle/base/declaration.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 144)
  for (const [i, n] of [1, 2, 7, 64].entries()) {
    const view = new DataView(k.memory.buffer)
    view.setUint32(ret + 8, ret + 16, true)
    view.setUint32(ret + 12, 36, true)
    new Uint8Array(k.memory.buffer, ret + 16, 36 * 8).fill(0xff)
    assert.equal(k.laser_gc_decl_trace(n, ret + 8, ret), 0)
    assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
    assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 36)], values.slice(i * 36, i * 36 + 36))
  }
  console.log('Wasm matched', values.length, 'Rust declaration observations')
}

if (name === 'calls') {
  const values = readFileSync(new URL('../oracle/base/calls.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  const inputs = [[0, 0], ...[0, 1, 7, 64].flatMap(n => [[1, n], [2, n]]), [3, 0], [3, 1]]
  assert.equal(values.length, inputs.length * 48)
  for (const [i, [game, arg]] of inputs.entries()) {
    const view = new DataView(k.memory.buffer)
    view.setUint32(ret + 8, ret + 16, true)
    view.setUint32(ret + 12, 48, true)
    new Uint8Array(k.memory.buffer, ret + 16, 48 * 8).fill(0xff)
    assert.equal(k.laser_gc_calls_trace(game, BigInt(arg), ret + 8, ret), 0)
    assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
    assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 48)], values.slice(i * 48, i * 48 + 48))
  }
  console.log('Wasm matched', values.length, 'Rust setup and tick observations')
}

if (name === 'registration') {
  const values = readFileSync(new URL('../oracle/base/registration.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 128)
  for (const [game, module] of ['', 'field', 'ordinary', 'scratch'].entries()) {
    const src = new TextEncoder().encode(module ? 'exact-game-core::registration::' + module : '')
    const view = new DataView(k.memory.buffer)
    view.setUint32(ret + 8, ret + 32, true)
    view.setUint32(ret + 12, src.length, true)
    new Uint8Array(k.memory.buffer, ret + 32, src.length).set(src)
    view.setUint32(ret + 16, ret + 96, true)
    view.setUint32(ret + 20, 32, true)
    new Uint8Array(k.memory.buffer, ret + 96, 32 * 8).fill(0xff)
    assert.equal(k.laser_gc_game_register_trace(game, ret + 8, ret + 16, ret), 0)
    assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
    assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 96, 32)], values.slice(game * 32, game * 32 + 32))
  }
  console.log('Wasm matched', values.length, 'Rust registration observations')
}

if (name === 'rebuild') {
  const values = readFileSync(new URL('../oracle/base/rebuild.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 72)
  for (const [i, children] of [0, 1, 2, 5, 9, 17].entries()) {
    const view = new DataView(k.memory.buffer)
    view.setUint32(ret + 8, ret + 16, true)
    view.setUint32(ret + 12, 12, true)
    new Uint8Array(k.memory.buffer, ret + 16, 12 * 8).fill(0xff)
    assert.equal(k.laser_gc_rebuild_trace(children, ret + 8, ret), 0)
    assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
    assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 12)], values.slice(i * 12, i * 12 + 12))
  }
  console.log('Wasm matched', values.length, 'Rust rebuild observations')
}

if (name === 'presentation') {
  const values = readFileSync(new URL('../oracle/base/presentation.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 228)
  for (const [i, n] of [1, 2, 7, 64, 1000, 64000, 0].entries()) {
    const size = n === 0 ? 12 : 36
    const view = new DataView(k.memory.buffer)
    view.setUint32(ret + 8, ret + 16, true)
    view.setUint32(ret + 12, size, true)
    new Uint8Array(k.memory.buffer, ret + 16, size * 8).fill(0xff)
    const result = n === 0
      ? k.laser_gc_present_resize_trace(ret + 8, ret)
      : k.laser_gc_present_field_trace(n, ret + 8, ret)
    assert.equal(result, 0)
    assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
    assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, size)], values.slice(i * 36, i * 36 + size))
  }
  console.log('Wasm matched', values.length, 'Rust presentation observations')
}

if (name === 'pending') {
  const values = readFileSync(new URL('../oracle/base/pending.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 72)
  for (const phase of [0, 1, 2]) {
    const view = new DataView(k.memory.buffer)
    view.setUint32(ret + 8, ret + 16, true)
    view.setUint32(ret + 12, 24, true)
    new Uint8Array(k.memory.buffer, ret + 16, 24 * 8).fill(0xff)
    assert.equal(k.laser_gc_pending_trace(phase, ret + 8, ret), 0)
    assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
    assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 24)], values.slice(phase * 24, phase * 24 + 24))
  }
  console.log('Wasm matched', values.length, 'Rust pending observations')
}

if (name === 'typed') {
  const values = readFileSync(new URL('../oracle/base/typed.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 144)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 144, true)
  new Uint8Array(k.memory.buffer, ret + 16, 144 * 8).fill(0xff)
  assert.equal(k.laser_gc_typed_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 144)], values)
  console.log('Wasm matched', values.length, 'Rust typed observations')
}

if (name === 'instance') {
  const values = readFileSync(new URL('../oracle/base/instance.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(Number)
  assert.equal(values.length, 576)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 576, true)
  new Uint8Array(k.memory.buffer, ret + 16, 576 * 4).fill(0xff)
  assert.equal(k.laser_gc_instance_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new Uint32Array(k.memory.buffer, ret + 16, 576)], values)
  console.log('Wasm matched', values.length, 'Rust owner comparisons')
}

if (name === 'capability') {
  const values = readFileSync(new URL('../oracle/base/capability.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 120)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 120, true)
  new Uint8Array(k.memory.buffer, ret + 16, 120 * 8).fill(0xff)
  assert.equal(k.laser_gc_capability_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 120)], values)
  console.log('Wasm matched', values.length, 'Rust capability observations')
}

if (name === 'lerp') {
  const values = readFileSync(new URL('../oracle/base/lerp.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(Number)
  assert.equal(values.length, 360)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 360, true)
  new Uint8Array(k.memory.buffer, ret + 16, 360 * 4).fill(0xff)
  assert.equal(k.laser_gc_lerp_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new Uint32Array(k.memory.buffer, ret + 16, 360)], values)
  console.log('Wasm matched', values.length, 'Rust track observations')
}

if (name === 'until') {
  const values = readFileSync(new URL('../oracle/base/until.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 148)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 148, true)
  new Uint8Array(k.memory.buffer, ret + 16, 148 * 8).fill(0xff)
  assert.equal(k.laser_gc_until_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 148)], values)
  console.log('Wasm matched', values.length, 'Rust until observations')
}

if (name === 'owner') {
  const values = readFileSync(new URL('../oracle/base/owner.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(Number)
  assert.equal(values.length, 256)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 256, true)
  new Uint8Array(k.memory.buffer, ret + 16, 256 * 4).fill(0xff)
  assert.equal(k.laser_gc_owner_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new Uint32Array(k.memory.buffer, ret + 16, 256)], values)
  console.log('Wasm matched', values.length, 'Rust render owner comparisons')
}

if (name === 'simread') {
  const values = readFileSync(new URL('../oracle/base/simread.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 64)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 64, true)
  new Uint8Array(k.memory.buffer, ret + 16, 64 * 8).fill(0xff)
  assert.equal(k.laser_gc_simread_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 64)], values)
  console.log('Wasm matched', values.length, 'Rust simulation observations')
}

if (name === 'camera') {
  const values = readFileSync(new URL('../oracle/base/camera.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(Number)
  assert.equal(values.length, 96)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 96, true)
  new Uint8Array(k.memory.buffer, ret + 16, 96 * 4).fill(0xff)
  assert.equal(k.laser_gc_camera_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new Uint32Array(k.memory.buffer, ret + 16, 96)], values)
  console.log('Wasm matched', values.length, 'Rust camera observations')
}

if (name === 'boundary') {
  const values = readFileSync(new URL('../oracle/base/boundary.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 112)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 112, true)
  new Uint8Array(k.memory.buffer, ret + 16, 112 * 8).fill(0xff)
  assert.equal(k.laser_gc_boundary_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 112)], values)
  console.log('Wasm matched', values.length, 'Rust boundary observations')
}

if (name === 'proof') {
  const values = readFileSync(new URL('../oracle/base/proof.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 120)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 120, true)
  new Uint8Array(k.memory.buffer, ret + 16, 120 * 8).fill(0xff)
  assert.equal(k.laser_gc_proof_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 120)], values)
  console.log('Wasm matched', values.length, 'Rust proof observations')
}

if (name === 'change') {
  const values = readFileSync(new URL('../oracle/base/change.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(Number)
  assert.equal(values.length, 54)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 54, true)
  new Uint8Array(k.memory.buffer, ret + 16, 54 * 4).fill(0xff)
  assert.equal(k.laser_gc_change_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new Uint32Array(k.memory.buffer, ret + 16, 54)], values)
  console.log('Wasm matched', values.length, 'Rust look change observations')
}

if (name === 'capwire') {
  const values = readFileSync(new URL('../oracle/base/capwire.txt', import.meta.url), 'utf8')
    .trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 300)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 16, true)
  view.setUint32(ret + 12, 300, true)
  new Uint8Array(k.memory.buffer, ret + 16, 300 * 8).fill(0xff)
  assert.equal(k.laser_gc_capwire_trace(ret + 8, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16, 300)], values)
  console.log('Wasm matched', values.length, 'Rust capability wire observations')
}

if (name === 'columnkind') {
  const input = readFileSync(new URL('../oracle/base/columnkind-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/columnkind.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 140)
  assert.equal(values.length, 240)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 140, true)
  view.setUint32(ret + 16, ret + 2048, true)
  view.setUint32(ret + 20, 240, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 140).set(input)
  new Uint8Array(k.memory.buffer, ret + 2048, 240 * 8).fill(0xff)
  assert.equal(k.laser_gc_columnkind_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 2048, 240)], values)
  console.log('Wasm matched', values.length, 'Rust column kind observations')
}

if (name === 'parsed') {
  const input = readFileSync(new URL('../oracle/base/parsed-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(Number)
  const values = readFileSync(new URL('../oracle/base/parsed.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(values.length, 312)
  let pos = 0
  for (let i = 0; i < 6; i++) {
    const n = input[pos++]
    assert.ok(n > 0 && n < 4096 - 32)
    const view = new DataView(k.memory.buffer)
    view.setUint32(ret + 8, ret + 32, true)
    view.setUint32(ret + 12, n, true)
    view.setUint32(ret + 16, ret + 4096, true)
    view.setUint32(ret + 20, 52, true)
    new Uint8Array(k.memory.buffer, ret + 32, n).set(input.slice(pos, pos + n))
    pos += n
    new Uint8Array(k.memory.buffer, ret + 4096, 52 * 8).fill(0xff)
    assert.equal(k.laser_gc_parsed_trace(ret + 8, ret + 16, ret), 0)
    assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
    assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 4096, 52)], values.slice(i * 52, i * 52 + 52))
  }
  assert.equal(pos, input.length)
  console.log('Wasm matched', values.length, 'Rust parsed section observations')
}

if (name === 'projection') {
  const input = readFileSync(new URL('../oracle/base/projection-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/projection.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 54)
  assert.equal(values.length, 264)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 54, true)
  view.setUint32(ret + 16, ret + 2048, true)
  view.setUint32(ret + 20, 264, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 54).set(input)
  new Uint8Array(k.memory.buffer, ret + 2048, 264 * 8).fill(0xff)
  assert.equal(k.laser_gc_projection_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 2048, 264)], values)
  console.log('Wasm matched', values.length, 'Rust projection observations')
}

if (name === 'seal') {
  const input = readFileSync(new URL('../oracle/base/seal-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/seal.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 2381)
  assert.equal(values.length, 252)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 2381, true)
  view.setUint32(ret + 16, ret + 24576, true)
  view.setUint32(ret + 20, 252, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 2381).set(input)
  new Uint8Array(k.memory.buffer, ret + 24576, 252 * 8).fill(0xff)
  assert.equal(k.laser_gc_seal_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 24576, 252)], values)
  console.log('Wasm matched', values.length, 'Rust seal observations')
}

if (name === 'resourcewire') {
  const input = readFileSync(new URL('../oracle/base/resourcewire-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/resourcewire.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 761)
  assert.equal(values.length, 441)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 761, true)
  view.setUint32(ret + 16, ret + 8192, true)
  view.setUint32(ret + 20, 441, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 761).set(input)
  new Uint8Array(k.memory.buffer, ret + 8192, 441 * 8).fill(0xff)
  assert.equal(k.laser_gc_resourcewire_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 8192, 441)], values)
  console.log('Wasm matched', values.length, 'Rust resourcewire observations')
}

if (name === 'loadhook') {
  const input = readFileSync(new URL('../oracle/base/loadhook-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/loadhook.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 960)
  assert.equal(values.length, 450)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 960, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 450, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 960).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 450 * 8).fill(0xff)
  assert.equal(k.laser_gc_loadhook_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 450)], values)
  console.log('Wasm matched', values.length, 'Rust load hook observations')
}

if (name === 'resourceinfo') {
  const input = readFileSync(new URL('../oracle/base/resourceinfo-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/resourceinfo.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 6)
  assert.equal(values.length, 111)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 6, true)
  view.setUint32(ret + 16, ret + 8192, true)
  view.setUint32(ret + 20, 111, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 6).set(input)
  new Uint8Array(k.memory.buffer, ret + 8192, 111 * 8).fill(0xff)
  assert.equal(k.laser_gc_resourceinfo_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 8192, 111)], values)
  console.log('Wasm matched', values.length, 'Rust resourceinfo observations')
}

if (name === 'recording') {
  const input = readFileSync(new URL('../oracle/base/recording-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/recording.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 1172)
  assert.equal(values.length, 1572)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 1172, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 1572, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 1172).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 1572 * 8).fill(0xff)
  assert.equal(k.laser_gc_recording_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 1572)], values)
  console.log('Wasm matched', values.length, 'Rust recording observations')
}

if (name === 'held') {
  const input = readFileSync(new URL('../oracle/base/held-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/held.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 1082)
  assert.equal(values.length, 64)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 1082, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 64, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 1082).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 64 * 8).fill(0xff)
  assert.equal(k.laser_gc_held_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 64)], values)
  console.log('Wasm matched', values.length, 'Rust held observations')
}

if (name === 'maker') {
  const input = readFileSync(new URL('../oracle/base/maker-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/maker.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 9)
  assert.equal(values.length, 62)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 9, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 62, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 9).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 62 * 8).fill(0xff)
  assert.equal(k.laser_gc_maker_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 62)], values)
  console.log('Wasm matched', values.length, 'Rust maker observations')
}

if (name === 'anchors') {
  const input = readFileSync(new URL('../oracle/base/anchors-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/anchors.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 608)
  assert.equal(values.length, 608)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 608, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 608, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 608).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 608 * 8).fill(0xff)
  assert.equal(k.laser_gc_anchors_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 608)], values)
  console.log('Wasm matched', values.length, 'Rust anchors observations')
}

if (name === 'actions') {
  const input = readFileSync(new URL('../oracle/base/actions-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/actions.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 122)
  assert.equal(values.length, 180)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 122, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 180, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 122).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 180 * 8).fill(0xff)
  assert.equal(k.laser_gc_actions_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 180)], values)
  console.log('Wasm matched', values.length, 'Rust actions observations')
}

if (name === 'mail') {
  const input = readFileSync(new URL('../oracle/base/mail-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/mail.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 1716)
  assert.equal(values.length, 102)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 1716, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 102, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 1716).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 102 * 8).fill(0xff)
  assert.equal(k.laser_gc_mail_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 102)], values)
  console.log('Wasm matched', values.length, 'Rust mail observations')
}

if (name === 'breaks') {
  const input = readFileSync(new URL('../oracle/base/breaks-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/breaks.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 704)
  assert.equal(values.length, 720)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 704, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 720, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 704).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 720 * 8).fill(0xff)
  assert.equal(k.laser_gc_breaks_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 720)], values)
  console.log('Wasm matched', values.length, 'Rust breaks observations')
}

if (name === 'wake') {
  const input = readFileSync(new URL('../oracle/base/wake-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/wake.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 850)
  assert.equal(values.length, 121)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 850, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 121, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 850).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 121 * 8).fill(0xff)
  assert.equal(k.laser_gc_wake_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 121)], values)
  console.log('Wasm matched', values.length, 'Rust wake observations')
}

if (name === 'rigslot') {
  const input = readFileSync(new URL('../oracle/base/rigslot-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/rigslot.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 198)
  assert.equal(values.length, 198)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 198, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 198, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 198).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 198 * 8).fill(0xff)
  assert.equal(k.laser_gc_rigslot_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 198)], values)
  console.log('Wasm matched', values.length, 'Rust rigslot observations')
}

if (name === 'runindex') {
  const input = readFileSync(new URL('../oracle/base/runindex-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/runindex.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 4486)
  assert.equal(values.length, 54)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 4486, true)
  view.setUint32(ret + 16, ret + 49152, true)
  view.setUint32(ret + 20, 54, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 4486).set(input)
  new Uint8Array(k.memory.buffer, ret + 49152, 54 * 8).fill(0xff)
  assert.equal(k.laser_gc_runindex_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 49152, 54)], values)
  console.log('Wasm matched', values.length, 'Rust runindex observations')
}

if (name === 'overlayroot') {
  const input = readFileSync(new URL('../oracle/base/overlayroot-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/overlayroot.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 8)
  assert.equal(values.length, 112)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 8, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 112, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 8).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 112 * 8).fill(0xff)
  assert.equal(k.laser_gc_overlayroot_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 112)], values)
  console.log('Wasm matched', values.length, 'Rust overlayroot observations')
}

if (name === 'roots') {
  const input = readFileSync(new URL('../oracle/base/roots-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/roots.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 14)
  assert.equal(values.length, 88)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 14, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 88, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 14).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 88 * 8).fill(0xff)
  assert.equal(k.laser_gc_roots_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 88)], values)
  console.log('Wasm matched', values.length, 'Rust roots observations')
}

if (name === 'paths') {
  const input = readFileSync(new URL('../oracle/base/paths-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/paths.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 136)
  assert.equal(values.length, 378)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 136, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 378, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 136).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 378 * 8).fill(0xff)
  assert.equal(k.laser_gc_paths_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 378)], values)
  console.log('Wasm matched', values.length, 'Rust paths observations')
}

if (name === 'prepare') {
  const input = readFileSync(new URL('../oracle/base/prepare-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/prepare.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 232)
  assert.equal(values.length, 126)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 232, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 126, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 232).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 126 * 8).fill(0xff)
  assert.equal(k.laser_gc_prepare_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 126)], values)
  console.log('Wasm matched', values.length, 'Rust prepare observations')
}

if (name === 'capture') {
  const input = readFileSync(new URL('../oracle/base/capture-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/capture.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 64)
  assert.equal(values.length, 292)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 64, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 292, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 64).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 292 * 8).fill(0xff)
  assert.equal(k.laser_gc_capture_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 292)], values)
  console.log('Wasm matched', values.length, 'Rust capture observations')
}

if (name === 'markcache') {
  const input = readFileSync(new URL('../oracle/base/markcache-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/markcache.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 45)
  assert.equal(values.length, 42)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 45, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 42, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 45).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 42 * 8).fill(0xff)
  assert.equal(k.laser_gc_markcache_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 42)], values)
  console.log('Wasm matched', values.length, 'Rust markcache observations')
}

if (name === 'pagehash') {
  const input = readFileSync(new URL('../oracle/base/pagehash-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/pagehash.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 168)
  assert.equal(values.length, 59)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 168, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 59, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 168).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 59 * 8).fill(0xff)
  assert.equal(k.laser_gc_pagehash_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 59)], values)
  console.log('Wasm matched', values.length, 'Rust pagehash observations')
}

if (name === 'bake') {
  const input = readFileSync(new URL('../oracle/base/bake-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/bake.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 24)
  assert.equal(values.length, 25)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 24, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 25, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 24).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 25 * 8).fill(0xff)
  assert.equal(k.laser_gc_bake_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 25)], values)
  console.log('Wasm matched', values.length, 'Rust bake observations')
}

if (name === 'loanq') {
  const input = readFileSync(new URL('../oracle/base/loanq-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/loanq.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 90)
  assert.equal(values.length, 128)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 90, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 128, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 90).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 128 * 8).fill(0xff)
  assert.equal(k.laser_gc_loanq_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 128)], values)
  console.log('Wasm matched', values.length, 'Rust loanq observations')
}

if (name === 'pieces') {
  const input = readFileSync(new URL('../oracle/base/pieces-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/pieces.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 432)
  assert.equal(values.length, 288)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 432, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 288, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 432).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 288 * 8).fill(0xff)
  assert.equal(k.laser_gc_pieces_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 288)], values)
  console.log('Wasm matched', values.length, 'Rust pieces observations')
}

if (name === 'factory') {
  const input = readFileSync(new URL('../oracle/base/factory-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/factory.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 132)
  assert.equal(values.length, 84)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 132, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 84, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 132).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 84 * 8).fill(0xff)
  assert.equal(k.laser_gc_factory_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 84)], values)
  console.log('Wasm matched', values.length, 'Rust factory observations')
}

if (name === 'loadcontent') {
  const input = readFileSync(new URL('../oracle/base/loadcontent-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/loadcontent.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 677)
  assert.equal(values.length, 116)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 677, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 116, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 677).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 116 * 8).fill(0xff)
  assert.equal(k.laser_gc_loadcontent_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 116)], values)
  console.log('Wasm matched', values.length, 'Rust loadcontent observations')
}

if (name === 'initialised') {
  const input = readFileSync(new URL('../oracle/base/initialised-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/initialised.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 54)
  assert.equal(values.length, 128)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 54, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 128, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 54).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 128 * 8).fill(0xff)
  assert.equal(k.laser_gc_initialised_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 128)], values)
  console.log('Wasm matched', values.length, 'Rust initialised observations')
}

if (name === 'summary') {
  const input = readFileSync(new URL('../oracle/base/summary-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/summary.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 27)
  assert.equal(values.length, 90)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 27, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 90, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 27).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 90 * 8).fill(0xff)
  assert.equal(k.laser_gc_summary_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 90)], values)
  console.log('Wasm matched', values.length, 'Rust summary observations')
}

if (name === 'rowread') {
  const input = readFileSync(new URL('../oracle/base/rowread-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/rowread.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 1018)
  assert.equal(values.length, 1232)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 1018, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 1232, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 1018).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 1232 * 8).fill(0xff)
  assert.equal(k.laser_gc_rowread_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 1232)], values)
  console.log('Wasm matched', values.length, 'Rust rowread observations')
}

if (name === 'listing') {
  const input = readFileSync(new URL('../oracle/base/listing-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/listing.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 154)
  assert.equal(values.length, 273)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 154, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 273, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 154).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 273 * 8).fill(0xff)
  assert.equal(k.laser_gc_listing_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 273)], values)
  console.log('Wasm matched', values.length, 'Rust listing observations')
}

if (name === 'identity') {
  const input = readFileSync(new URL('../oracle/base/identity-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/identity.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 120)
  assert.equal(values.length, 457)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 120, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 457, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 120).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 457 * 8).fill(0xff)
  assert.equal(k.laser_gc_identity_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 457)], values)
  console.log('Wasm matched', values.length, 'Rust identity observations')
}

if (name === 'track') {
  const input = readFileSync(new URL('../oracle/base/track-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/track.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 3384)
  assert.equal(values.length, 2409)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 3384, true)
  view.setUint32(ret + 16, ret + 32768, true)
  view.setUint32(ret + 20, 2409, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 3384).set(input)
  new Uint8Array(k.memory.buffer, ret + 32768, 2409 * 8).fill(0xff)
  assert.equal(k.laser_gc_track_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 32768, 2409)], values)
  console.log('Wasm matched', values.length, 'Rust track observations')
}

if (name === 'anchorkey') {
  const input = readFileSync(new URL('../oracle/base/anchorkey-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/anchorkey.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 80)
  assert.equal(values.length, 750)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 80, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 750, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 80).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 750 * 8).fill(0xff)
  assert.equal(k.laser_gc_anchorkey_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 750)], values)
  console.log('Wasm matched', values.length, 'Rust anchorkey observations')
}

if (name === 'pubshape') {
  const input = readFileSync(new URL('../oracle/base/pubshape-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/pubshape.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 28)
  assert.equal(values.length, 65)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 28, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 65, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 28).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 65 * 8).fill(0xff)
  assert.equal(k.laser_gc_pubshape_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 65)], values)
  console.log('Wasm matched', values.length, 'Rust pubshape observations')
}

if (name === 'blockbind') {
  const input = readFileSync(new URL('../oracle/base/blockbind-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/blockbind.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 96)
  assert.equal(values.length, 120)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 96, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 120, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 96).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 120 * 8).fill(0xff)
  assert.equal(k.laser_gc_blockbind_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 120)], values)
  console.log('Wasm matched', values.length, 'Rust blockbind observations')
}

if (name === 'tickets') {
  const input = readFileSync(new URL('../oracle/base/tickets-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/tickets.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 948)
  assert.equal(values.length, 1422)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 948, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 1422, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 948).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 1422 * 8).fill(0xff)
  assert.equal(k.laser_gc_tickets_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 1422)], values)
  console.log('Wasm matched', values.length, 'Rust tickets observations')
}

if (name === 'ordkeys') {
  const input = readFileSync(new URL('../oracle/base/ordkeys-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/ordkeys.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 572)
  assert.equal(values.length, 715)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 572, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 715, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 572).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 715 * 8).fill(0xff)
  assert.equal(k.laser_gc_ordkeys_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 715)], values)
  console.log('Wasm matched', values.length, 'Rust ordkeys observations')
}

if (name === 'scopetable') {
  const input = readFileSync(new URL('../oracle/base/scopetable-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/scopetable.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 186)
  assert.equal(values.length, 549)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 186, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 549, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 186).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 549 * 8).fill(0xff)
  assert.equal(k.laser_gc_scopetable_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 549)], values)
  console.log('Wasm matched', values.length, 'Rust scopetable observations')
}

if (name === 'describe') {
  const input = readFileSync(new URL('../oracle/base/describe-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/describe.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 138)
  assert.equal(values.length, 1095)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 138, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 1095, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 138).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 1095 * 8).fill(0xff)
  assert.equal(k.laser_gc_describe_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 1095)], values)
  console.log('Wasm matched', values.length, 'Rust describe observations')
}

if (name === 'sections') {
  const input = readFileSync(new URL('../oracle/base/sections-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/sections.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 1018)
  assert.equal(values.length, 1153)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 1018, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 1153, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 1018).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 1153 * 8).fill(0xff)
  assert.equal(k.laser_gc_sections_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 1153)], values)
  console.log('Wasm matched', values.length, 'Rust sections observations')
}

if (name === 'depusers') {
  const input = readFileSync(new URL('../oracle/base/depusers-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/depusers.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 812)
  assert.equal(values.length, 264)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 812, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 264, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 812).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 264 * 8).fill(0xff)
  assert.equal(k.laser_gc_depusers_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 264)], values)
  console.log('Wasm matched', values.length, 'Rust depusers observations')
}

if (name === 'scopeloans') {
  const input = readFileSync(new URL('../oracle/base/scopeloans-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/scopeloans.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 48)
  assert.equal(values.length, 312)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 48, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 312, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 48).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 312 * 8).fill(0xff)
  assert.equal(k.laser_gc_scopeloans_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 312)], values)
  console.log('Wasm matched', values.length, 'Rust scopeloans observations')
}

if (name === 'gameterms') {
  const input = readFileSync(new URL('../oracle/base/gameterms-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/gameterms.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 128)
  assert.equal(values.length, 215)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 128, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 215, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 128).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 215 * 8).fill(0xff)
  assert.equal(k.laser_gc_gameterms_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 215)], values)
  console.log('Wasm matched', values.length, 'Rust gameterms observations')
}

if (name === 'scratchslot') {
  const input = readFileSync(new URL('../oracle/base/scratchslot-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/scratchslot.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 36)
  assert.equal(values.length, 144)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 36, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 144, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 36).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 144 * 8).fill(0xff)
  assert.equal(k.laser_gc_scratchslot_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 144)], values)
  console.log('Wasm matched', values.length, 'Rust scratchslot observations')
}

if (name === 'lookdecode') {
  const input = readFileSync(new URL('../oracle/base/lookdecode-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/lookdecode.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 203)
  assert.equal(values.length, 70)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 203, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 70, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 203).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 70 * 8).fill(0xff)
  assert.equal(k.laser_gc_lookdecode_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 70)], values)
  console.log('Wasm matched', values.length, 'Rust lookdecode observations')
}

if (name === 'payloadread') {
  const input = readFileSync(new URL('../oracle/base/payloadread-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/payloadread.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 359)
  assert.equal(values.length, 1368)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 359, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 1368, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 359).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 1368 * 8).fill(0xff)
  assert.equal(k.laser_gc_payloadread_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 1368)], values)
  console.log('Wasm matched', values.length, 'Rust payloadread observations')
}

if (name === 'scratchrun') {
  const input = readFileSync(new URL('../oracle/base/scratchrun-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/scratchrun.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 72)
  assert.equal(values.length, 384)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 72, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 384, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 72).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 384 * 8).fill(0xff)
  assert.equal(k.laser_gc_scratchrun_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 384)], values)
  console.log('Wasm matched', values.length, 'Rust scratchrun observations')
}

if (name === 'adopted') {
  const input = readFileSync(new URL('../oracle/base/adopted-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/adopted.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 315)
  assert.equal(values.length, 270)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 315, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 270, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 315).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 270 * 8).fill(0xff)
  assert.equal(k.laser_gc_adopted_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 270)], values)
  console.log('Wasm matched', values.length, 'Rust adopted observations')
}

if (name === 'stagebatch') {
  const input = readFileSync(new URL('../oracle/base/stagebatch-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/stagebatch.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 528)
  assert.equal(values.length, 411)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 528, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 411, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 528).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 411 * 8).fill(0xff)
  assert.equal(k.laser_gc_stagebatch_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 411)], values)
  console.log('Wasm matched', values.length, 'Rust stagebatch observations')
}

if (name === 'worldbatch') {
  const input = readFileSync(new URL('../oracle/base/worldbatch-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/worldbatch.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 528)
  assert.equal(values.length, 479)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 528, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 479, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 528).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 479 * 8).fill(0xff)
  assert.equal(k.laser_gc_worldbatch_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 479)], values)
  console.log('Wasm matched', values.length, 'Rust worldbatch observations')
}

if (name === 'resourceedit') {
  const input = readFileSync(new URL('../oracle/base/resourceedit-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/resourceedit.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 92)
  assert.equal(values.length, 735)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 92, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 735, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 92).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 735 * 8).fill(0xff)
  assert.equal(k.laser_gc_resourceedit_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 735)], values)
  console.log('Wasm matched', values.length, 'Rust resourceedit observations')
}

if (name === 'resbind') {
  const input = readFileSync(new URL('../oracle/base/resbind-input.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  const values = readFileSync(new URL('../oracle/base/resbind.txt', import.meta.url), 'utf8').trim().split(/\s+/).map(BigInt)
  assert.equal(input.length, 20)
  assert.equal(values.length, 225)
  const view = new DataView(k.memory.buffer)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, 20, true)
  view.setUint32(ret + 16, ret + 16384, true)
  view.setUint32(ret + 20, 225, true)
  new BigUint64Array(k.memory.buffer, ret + 32, 20).set(input)
  new Uint8Array(k.memory.buffer, ret + 16384, 225 * 8).fill(0xff)
  assert.equal(k.laser_gc_resbind_trace(ret + 8, ret + 16, ret), 0)
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1)
  assert.deepEqual([...new BigUint64Array(k.memory.buffer, ret + 16384, 225)], values)
  console.log('Wasm matched', values.length, 'Rust resbind observations')
}
