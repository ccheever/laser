import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const out = api.__heap_base.value
if (out >= api.memory.buffer.byteLength) api.memory.grow(1)
const memory = new Uint8Array(api.memory.buffer)
const tests = Object.keys(api).filter(name => name.startsWith('laser_test_shared_'))
assert.ok(tests.length)
for (const name of tests) {
  memory[out] = 2
  assert.equal(api[name](out), 0, name)
  assert.equal(memory[out], 1, name)
}
console.log(tests.length)

// Exercise failed requires before any edit, even on an otherwise valid loan.
const p = (out + 7) & ~7
if (api.memory.buffer.byteLength < p + 160) api.memory.grow(1)
const view = new DataView(api.memory.buffer)
const word = (offset, value) => view.setUint32(p + offset, value, true)
const fails = run => {
  const before = new Uint8Array(api.memory.buffer, p, 152).slice()
  assert.equal(run(), 4)
  assert.deepEqual(new Uint8Array(api.memory.buffer, p, 152), before)
}
if (api.laser_gm_directory_edit) {
  word(0, 2)
  word(4, 1)
  fails(() => api.laser_gm_directory_capacity(p, 8, p + 152))
  word(0, 0)
  word(4, 9)
  fails(() => api.laser_gm_directory_capacity(p, 8, p + 152))
  word(8, p + 40)
  word(12, 8)
  word(16, p + 104)
  word(20, 8)
  const edit = () => api.laser_gm_directory_edit(p, p + 8, p + 16, 7n, 0, p + 152)
  fails(edit)
  word(0, 1)
  word(4, 0)
  fails(edit)
  word(0, 0)
  word(20, 7)
  fails(edit)
  fails(() => api.laser_gm_directory_find(p + 8, p + 16, 7n, p + 152))
  fails(() => api.laser_gm_directory_next(p + 16, 8, p + 152))
}
if (api.laser_gm_account_reply) {
  word(0, 2)
  word(4, 0)
  word(24, p + 40)
  word(28, 7)
  word(32, p + 104)
  word(36, 8)
  const reply = () => api.laser_gm_account_reply(p, p + 24, p + 32, 1, 0, 1n, p + 152)
  fails(reply)
  word(28, 8)
  word(4, 9)
  fails(reply)
}
if (api.laser_gm_layers_edit) {
  word(0, 9)
  word(8, p + 40)
  word(12, 8)
  fails(() => api.laser_gm_layers_capacity(p, 8, p + 152))
  fails(() => api.laser_gm_layers_find(p, p + 8, 1, p + 152))
  fails(() => api.laser_gm_layers_edit(p, p + 8, 1, 0, p + 152))
}
if (api.laser_gm_surface_drawable) {
  fails(() => api.laser_gm_surface_drawable(3, 0, 0, 0, p + 152))
  fails(() => api.laser_gm_surface_drawable(0, 3, 0, 0, p + 152))
  word(16, 256)
  fails(() => api.laser_gm_surface_observe(p, 0, 0, 0, 0n, 0n, p + 152))
  fails(() => api.laser_gm_surface_missing(p, 3, 0, 0, 0, 0, p + 152))
}
if (api.laser_gm_object_resolve) {
  word(8, p + 40)
  word(12, 1)
  word(16, p + 48)
  word(20, 2)
  word(24, p + 56)
  word(28, 1)
  word(32, p + 64)
  word(36, 1)
  const resolve = () => api.laser_gm_object_resolve(p + 8, p + 16, p + 24, p + 32, 4n, p + 152)
  fails(resolve)
  word(20, 1)
  word(36, 2)
  view.setBigUint64(p + 40, 4n, true)
  word(48, 2) // A staged hit must not hide a malformed live loan.
  fails(resolve)
}
if (api.laser_gm_layer_raw) {
  word(24, 2)
  fails(() => api.laser_gm_layer_raw(p, 1, p + 152))
  fails(() => api.laser_gm_layer_drop(p, p + 152))
}
if (api.laser_gm_counts_add) {
  fails(() => api.laser_gm_counts_add(p, 18, 1n, p + 152))
}
const guards = Object.keys(api).filter(x => x.startsWith('laser_gm_bad_gm_'))
assert.equal(guards.length, 2 * tests.filter(name => name.startsWith('laser_test_shared_rows_')).length)
for (const name of guards) {
  assert.equal(api[name](p + 152), 4, name)
}
if (api.laser_gm_order_guard) {
  for (const edit of [0, 1]) for (let i = 0; i < 4; i++) {
    assert.equal(api.laser_gm_order_guard(i, edit, p + 152), 4)
  }
  word(0, p + 96)
  word(4, 8)
  const a = p + 16
  const b = p + 48
  for (const offset of [24, 56]) {
    word(24, 0)
    word(28, 8)
    word(56, 0)
    word(60, 8)
    for (const [start, count] of [[9, 0], [0, 9], [7, 2]]) {
      word(offset, start)
      word(offset + 4, count)
      fails(() => api.laser_gm_order_compare(p, a, b, p + 152))
    }
  }
}
if (api.laser_gm_signal_open) {
  word(0, 5)
  word(24, 0)
  fails(() => api.laser_gm_signal_open(p, 5, 2n, 3n, p + 152))
  fails(() => api.laser_gm_signal_finish(p, 1n, 1, 1, 4n, 4n, p + 152))
}
if (api.laser_gm_link_deliver) {
  fails(() => api.laser_gm_link_deliver(p, 7n, 8n, 0, 1, p + 152))
}
if (api.laser_gm_texture_request) {
  // Borrow a GmTextureCopy, one GdRect, the output packet and its return slot.
  if (api.memory.buffer.byteLength < p + 192) api.memory.grow(1)
  const v = new DataView(api.memory.buffer)
  const u32 = (off, n) => v.setUint32(p + off, n, true)
  const inputs = new Uint8Array(api.memory.buffer, p, 80)
  const packet = new Uint8Array(api.memory.buffer, p + 80, 104)
  inputs.fill(0)
  for (const [i,n] of [1n, 0x200000003n, 0x100000004n, 2n].entries()) v.setBigUint64(p + i*8,n,true)
  u32(36, 7)
  u32(40, 9)
  u32(48, p + 64)
  u32(56, p + 80)
  for (const [i,n] of [5,6,17,18].entries()) u32(64 + i*4, n)
  for (const read of [0, 1]) {
    for (let n = 0; n <= 14; n++) {
      u32(52, n === 13 ? 0 : 1)
      u32(60, Math.min(n, 13))
      packet.fill(0xa5)
      u32(184, 42)
      const before = inputs.slice()
      assert.equal(api.laser_gm_texture_request(p, p + 48, read, p + 56, p + 184), 0)
      assert.deepEqual(inputs, before)
      if (n < 14) {
        assert.equal(v.getUint32(p + 184, true), 0)
        assert.ok(packet.every(b => b === 0xa5))
      } else {
        assert.equal(v.getUint32(p + 184, true), read ? 1 : 2)
        const words = read ? [2,7,9,5,6,0,17,18,1,1,0x200000003,0x100000004,0]
                           : [1,0x200000003,0x100000004,0,17,18,1,2,7,9,5,6,0]
        for (const [i,value] of words.entries()) assert.equal(v.getBigUint64(p + 80 + i*8,true),BigInt(value))
      }
    }
  }
}
