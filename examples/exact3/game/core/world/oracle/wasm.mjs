import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

for (const [file, module, method] of [
  ['difference/differences.bin', 'difference/difference.wasm', 'laser_gc_resource_delta_replay'],
  ['entities/entities.bin', 'entities/entities.wasm', 'laser_gc_entities_replay'],
  ['capabilities/capabilities.bin', 'capabilities/capabilities.wasm', 'laser_gc_capabilities_replay'],
  ['construct/construct.bin', 'construct/construct.wasm', 'laser_gc_construct_replay'],
  ['lending.bin', 'lend_driver.wasm', 'laser_gc_lending_replay'],
  ['staging.bin', 'driver.wasm', 'laser_gc_world_replay'],
  ['callbacks.bin', 'callbacks.wasm', 'laser_gc_callback_replay'],
  ['hash.bin', 'hash.wasm', 'laser_gc_resource_plan_replay'],
  ['restore.bin', 'restore.wasm', 'laser_gc_restore_replay'],
  ['columns.bin', 'columns.wasm', 'laser_gc_columns_replay'],
  ['directory.bin', 'directory.wasm', 'laser_gc_resource_directory_replay'],
  ['writes.bin', 'writes.wasm', 'laser_gc_resource_write_replay'],
  ['proof.bin', 'games.wasm', 'laser_gc_proof_games'],
  ['proof.bin', 'proof.wasm', 'laser_gc_proof_replay'],
  ['loans.bin', 'driver.wasm', 'laser_gc_scratch_replay'],
  ['resources.bin', 'res_driver.wasm', 'laser_gc_resources_replay'],
]) {
  const { instance } = await WebAssembly.instantiate(readFileSync(module))
  const k = instance.exports
  const run = k[method]
  const ret = k.__heap_base.value
  const trace = readFileSync(file)
  k.memory.grow(Math.ceil((trace.length + 32) / 65536))
  const view = new DataView(k.memory.buffer)
  new Uint8Array(k.memory.buffer, ret + 32, trace.length).set(trace)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, trace.length, true)
  assert.equal(run(ret + 8, ret), 0)
  assert.equal(view.getUint32(ret, true), 0, 'first divergent trace offset + 1')
  console.log('Wasm matched', file)
}
