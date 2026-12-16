// Invoke the same K producer that the native caller exercises. Keep the
// descriptor and return slot disjoint from the 8 KiB destination loan.
import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance:{exports:k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base = k.memory.grow(1)*65536
const results = []
for (let i = 0; i < Number(process.argv[3]); ++i) {
  const mem = Buffer.from(k.memory.buffer)
  mem.writeUInt32LE(base+32,base)
  mem.writeUInt32LE(8192,base+4)
  mem.writeUInt32LE(0,base+8)
  assert.equal(k.laser_forma_handoff_input(i,base,base+8),0)
  const after = Buffer.from(k.memory.buffer)
  const n = after.readUInt32LE(base+8)
  assert(n>4 && n<=8192)
  results.push(after.subarray(base+36,base+32+n).toString("hex"))
}
console.log(JSON.stringify(results))
