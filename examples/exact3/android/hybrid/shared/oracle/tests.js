const assert = require("node:assert/strict");
const fs = require("node:fs");
const code = new WebAssembly.Module(fs.readFileSync("cases.wasm"));
assert.deepEqual(WebAssembly.Module.imports(code), []);
const instance = new WebAssembly.Instance(code).exports;
const slot = instance.memory.grow(1) * 65536;
const bytes = new Uint8Array(instance.memory.buffer);
let count = 0;
for (const [name, run] of Object.entries(instance)) {
  if (!name.startsWith("laser_test_ah_")) continue;
  bytes[slot] = 0;
  assert.equal(run(slot), 0, name);
  assert.equal(bytes[slot], 1, name);
  count++;
}
if (instance.laser_ah_live_reset !== undefined) {
  const view = new DataView(instance.memory.buffer);
  for (const i of [8,16,24]) {
    view.setUint32(slot+i, slot+32+i, true);
    view.setUint32(slot+i+4, 0, true);
  }
  // Empty index with no destination storage. K does not permit a
  // zero-length FixedArray, so exercise the exact empty loan here.
  view.setUint32(slot+32, slot+96, true);
  view.setUint32(slot+36, 1, true);
  view.setUint32(slot+96, 0, true);
  view.setBigUint64(slot, 3n, true);
  assert.equal(instance.laser_ah_live_index(slot+32, slot+8, slot+16, slot+24, slot), 0);
  assert.equal(view.getBigUint64(slot, true), 0n);
  bytes[slot] = 1;
  assert.equal(instance.laser_ah_live_reset(slot + 8, slot), 0);
  assert.equal(bytes[slot], 0);
  bytes[slot] = 1;
  assert.equal(instance.laser_ah_live_publish(slot + 8, slot + 16, slot + 24, slot), 0);
  assert.equal(bytes[slot], 0);
}
assert.ok(count > 0);
if (instance.laser_ah_index_reset !== undefined) {
  const view = new DataView(instance.memory.buffer);
  for (const [at,bank,size] of [[8,80,0],[16,88,3],[24,104,0]]) {
    view.setUint32(slot+at,slot+bank,true);
    view.setUint32(slot+at+4,size,true);
  }
  bytes[slot]=1;
  assert.equal(instance.laser_ah_index_reset(slot+8,slot),0);
  assert.equal(bytes[slot],0);
  assert.equal(instance.laser_ah_index_count(slot+8,slot),0);
  assert.equal(view.getUint32(slot,true),0xffffffff);
  assert.equal(instance.laser_ah_index_reset(slot+16,slot),0);
  assert.equal(bytes[slot],1);
  assert.equal(instance.laser_ah_index_set(slot+16,slot+8,7,slot+24,0,slot),0);
  assert.equal(view.getBigUint64(slot,true),0n);
  assert.equal(instance.laser_ah_index_get(slot+16,0,7,slot),0);
  assert.equal(view.getBigUint64(slot,true),0n);
  assert.equal(instance.laser_ah_index_key(slot+16,0,slot),0);
  assert.equal(view.getBigUint64(slot,true),7n);
}
if (instance.laser_ah_modal_publish !== undefined) {
  const view = new DataView(instance.memory.buffer);
  for (const [at,bank,size] of [[8,80,0],[16,88,1],[24,104,0],[32,112,0]]) {
    view.setUint32(slot+at,slot+bank,true);
    view.setUint32(slot+at+4,size,true);
  }
  view.setUint32(slot+88,0,true);
  assert.equal(instance.laser_ah_modal_publish(slot+16,slot+8,slot+24,0,slot),0);
  assert.equal(view.getBigUint64(slot,true),0n);
  assert.equal(instance.laser_ah_modal_publish(slot+32,slot+8,slot+24,0,slot),0);
  assert.equal(view.getBigUint64(slot,true),0xffffffffffffffffn);
}
if (instance.laser_ah_accent_reset !== undefined) {
  const view = new DataView(instance.memory.buffer);
  for (const [at,bank,size] of [[8,80,0],[16,88,1],[24,96,0],[32,112,3],[40,128,0],[48,136,1]]) {
    view.setUint32(slot+at,slot+bank,true);
    view.setUint32(slot+at+4,size,true);
  }
  for(const [f,b] of [[8,16],[16,8]]){
    assert.equal(instance.laser_ah_accent_reset(slot+f,slot+b,slot),0);
    assert.equal(bytes[slot],0);
    assert.equal(instance.laser_ah_accent_change(slot+f,slot+24,slot+b,slot+32,0,slot+40,0,slot),0);
    assert.equal(view.getUint32(slot,true),0);
  }
  assert.equal(instance.laser_ah_accent_members(slot+8,0,slot),0);
  assert.equal(view.getBigUint64(slot,true),0xffffffffffffffffn);
  assert.equal(instance.laser_ah_accent_reset(slot+16,slot+48,slot),0);
  assert.equal(bytes[slot],1);
  assert.equal(instance.laser_ah_accent_members(slot+48,0,slot),0);
  assert.equal(view.getBigUint64(slot,true),0n);
}
if (instance.laser_ah_path_reset !== undefined) {
  const view = new DataView(instance.memory.buffer);
  for (const at of [8,16,24,32]) {
    view.setUint32(slot+at,slot+64+at,true);
    view.setUint32(slot+at+4,0,true);
  }
  assert.equal(instance.laser_ah_path_reset(slot+8,slot),0);
  assert.equal(bytes[slot],0);
  assert.equal(instance.laser_ah_path_publish(slot+8,slot+16,slot+24,slot+32,slot),0);
  assert.equal(view.getBigUint64(slot,true),0xffffffffffffffffn);
  assert.equal(instance.laser_ah_path_live(slot+8,slot),0);
  assert.equal(view.getUint32(slot,true),0xffffffff);
  assert.equal(instance.laser_ah_path_mark(slot+8,slot+16,0,slot),0);
  assert.equal(view.getUint32(slot,true),0);
}
if (instance.laser_ah_popped_publish !== undefined) {
  const view = new DataView(instance.memory.buffer);
  for (const at of [8,16,24]) {
    view.setUint32(slot+at,slot+64+at,true);
    view.setUint32(slot+at+4,0,true);
  }
  assert.equal(instance.laser_ah_popped_publish(slot+8,slot+16,slot+24,slot),0);
  assert.equal(view.getBigUint64(slot,true),0xffffffffffffffffn);
}
if (instance.laser_ah_cancel_init !== undefined) {
  const view = new DataView(instance.memory.buffer);
  view.setUint32(slot+8,slot+64,true);
  view.setUint32(slot+12,0,true);
  bytes[slot]=1;
  assert.equal(instance.laser_ah_cancel_init(slot+8,slot),0);
  assert.equal(bytes[slot],0);
}
if (instance.laser_ah_invoker_detach !== undefined) {
  const view = new DataView(instance.memory.buffer);
  for (const at of [8,16]) {
    view.setUint32(slot+at,slot+64+at,true);
    view.setUint32(slot+at+4,0,true);
  }
  assert.equal(instance.laser_ah_invoker_detach(slot+8,0,slot),0);
  assert.equal(view.getUint32(slot,true),0xffffffff);
  view.setUint32(slot+12,1,true);
  view.setUint32(slot+72,0,true);
  assert.equal(instance.laser_ah_invoker_defer(slot+8,slot+16,33,1,slot),0);
  assert.equal(view.getBigUint64(slot,true),2n);
}
if (instance.laser_ah_commit_keep !== undefined) {
  const view = new DataView(instance.memory.buffer);
  // Empty storage requests ten words. A missing key output refuses even
  // when there would otherwise be space for a commit.
  for (const [at,n] of [[8,2],[16,0],[24,0],[32,6],[40,0],[48,1]]) {
    view.setUint32(slot+at,slot+at*16,true);
    view.setUint32(slot+at+4,n,true);
  }
  const keep = () => {
    assert.equal(instance.laser_ah_commit_keep(slot+8,slot+16,slot+24,
      1n,0,slot+32,slot+40,slot+48,slot),0);
    return view.getBigUint64(slot,true);
  };
  assert.equal(keep(),0xa00000000n);
  assert.equal(instance.laser_ah_commit_retire(slot+8,slot+16,slot+24,1n,slot),0);
  assert.equal(bytes[slot],0);
  view.setUint32(slot+52,0,true);
  assert.equal(keep(),0xffffffffffffffffn);
}
console.log(count);
