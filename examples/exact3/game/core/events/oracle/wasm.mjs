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
