// The complete 64-owner stage uses 745 KiB of output plus the crowd
// record. Lend it as Wasm memory without depending on a test stack.
import { strict as assert } from 'node:assert'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync('suite.wasm'))
const k = instance.exports
const result = k.__heap_base.value
k.memory.grow(16)
const ram = Buffer.from(k.memory.buffer)
const vector = name => Buffer.from(readFileSync(new URL(name, import.meta.url), 'ascii').replace(/\s/g, ''), 'hex')
const crowd = vector('crowd.hex')
const arm = vector('arm.hex')
const size = crowd.readUInt32LE(0)
const model = crowd.subarray(4, 4 + size)
// Each Rust row contains the clock count, nine u64 clock words, then
// world and skinning matrices. The second row uses the half-time clip.
const bytes = 64 * 48
const at = 4 + size + 76 + 2 * bytes + 76
const world = crowd.subarray(at, at + bytes)
const palette = crowd.subarray(at + bytes, at + 2 * bytes)
let next = result + 160
const sizes = [size, 40960, 49152, 49152, 768, 200704, 260]
const buffers = []
const desc = sizes.map((n, i) => {
  const p = result + 32 + i * 16
  const length = n * (i === 0 || i === 5 ? 1 : 4)
  ram.writeUInt32LE(next, p)
  ram.writeUInt32LE(n, p + 4)
  buffers.push(ram.subarray(next, next + length))
  next = (next + length + 15) & ~15
  return p
})
assert(next <= ram.length)
function work(stage, frames, status, invoke = k.laser_g3_palette_work) {
  for (const b of buffers.slice(1)) b.fill(0xa5)
  assert.equal(invoke(desc[0], stage, frames, ...desc.slice(1), result), 0)
  assert.equal(ram.readUInt32LE(result), status)
  if (status === 0) assert.equal(ram.readBigUInt64LE(result + 8), BigInt(frames))
  return ram.readUInt32LE(result + 4)
}
model.copy(buffers[0])
work(3, 0, 1)
for (let i = 1; i < sizes.length; ++i) {
  ram.writeUInt32LE(sizes[i] - 1, desc[i] + 4)
  work(2, 1, 2)
  ram.writeUInt32LE(sizes[i], desc[i] + 4)
}
ram.writeUInt32LE(0, desc[0] + 4)
work(0, 1, 820)
const small = arm.readUInt32LE(0)
arm.copy(buffers[0], 0, 4, 4 + small)
ram.writeUInt32LE(small, desc[0] + 4)
work(1, 1, 3)
// Two otherwise valid records differ from the workload in only
// one count. The borrowed geometry binds only joints zero and one.
const clips = 40 + model.readUInt32LE(8) + 128 * 56
const fewer = Buffer.concat([model.subarray(0, clips - 56), model.subarray(clips)])
fewer.writeUInt32LE(63, 16)
const without = Buffer.concat([model.subarray(0, clips), model.subarray(clips + 24, clips + 24 + 8 + 60),
  model.subarray(size - model.readUInt32LE(32))])
without.writeUInt32LE(0, 20)
without.writeUInt32LE(0, 28)
for (const fixture of [fewer, without]) {
  fixture.copy(buffers[0])
  ram.writeUInt32LE(fixture.length, desc[0] + 4)
  work(1, 1, 3)
}
ram.writeUInt32LE(size, desc[0] + 4)
model.copy(buffers[0])
const [, poses, worlds, palettes, sockets, device, commands] = buffers
const scalar = work(0, 1, 0)
assert.equal(scalar, poses.readUInt32LE(24))
for (let i = 1; i < 64; ++i) assert(poses.subarray(0, 2560).equals(poses.subarray(i * 2560, (i + 1) * 2560)))
let sum = 0
for (let i = 0; i < 128; ++i) sum = (sum + (i < 64 ? world : palette).readUInt32LE((i % 64) * 48)) >>> 0
assert.equal(work(1, 128, 0), sum)
for (let i = 0; i < 64; ++i) {
  assert(sockets.subarray(i * 48, (i + 1) * 48).equals(world.subarray(48, 96)))
}
assert.equal(work(2, 3, 0), 3 * 200704)
const identity = Buffer.alloc(64)
for (const w of [0, 5, 10, 12]) identity.writeFloatLE(1, w * 4)
function command(i, expected) {
  for (const [j, word] of expected.entries()) assert.equal(commands.readUInt32LE(i * 16 + j * 4), word)
}
command(0, [0, 0, 0, 196608])
for (let i = 0; i < 64; ++i) {
  assert(worlds.subarray(i * bytes, (i + 1) * bytes).equals(world))
  assert(palettes.subarray(i * bytes, (i + 1) * bytes).equals(palette))
  assert(device.subarray(i * bytes, (i + 1) * bytes).equals(palette))
  const start = 196608 + i * 64
  assert(device.subarray(start, start + 64).equals(identity))
  command(i + 1, [1, i * 64, start, 64])
}

// The stock inverse binds have the same first coefficient as the
// world rows. Scale the first joint's x column to distinguish them.
const bind = 40 + model.readUInt32LE(8) + 64 * 56 + 8
assert.equal(model.readFloatLE(bind), 1)
buffers[0].writeFloatLE(0.5, bind)
const scaled = Buffer.alloc(4)
scaled.writeFloatLE(world.readFloatLE(0) * 0.5)
const different = (sum - palette.readUInt32LE(0) + scaled.readUInt32LE(0)) >>> 0
assert.notEqual(sum, different)
assert.equal(work(1, 128, 0), different)
// In the probe, stage one has to replace stale matrices after the
// warm-up even when every owner retains the same input pose.
assert.equal(typeof k.laser_g3_probe_recompose, 'function')
assert.equal(work(1, 128, 0, k.laser_g3_probe_recompose), different)
assert(worlds.subarray(0, bytes).equals(world))
assert.equal(palettes.readUInt32LE(0), scaled.readUInt32LE(0))
