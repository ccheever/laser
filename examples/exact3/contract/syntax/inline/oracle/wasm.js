const fs = require('node:fs')
const assert = require('node:assert/strict')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('lib.wasm'))).exports
const base = api.memory.grow(1) * 65536
const mem = Buffer.from(api.memory.buffer)
let pos, desc, n = 0
function loan(bytes) {
  mem.writeUInt32LE(pos, desc)
  mem.writeUInt32LE(bytes.length, desc + 4)
  bytes.copy(mem, pos)
  pos += bytes.length
  desc += 8
  return desc - 8
}
for (const line of fs.readFileSync('names.txt', 'utf8').trimEnd().split('\n')) {
  const [s, arg, expected] = line.split(' ')
  desc = base
  pos = base + 64
  const name = loan(Buffer.from(s, 'hex'))
  const lifted = arg.startsWith('+')
  const args = lifted ? [name, Number(arg)] : [loan(Buffer.from(arg, 'hex')), name]
  const dst = loan(Buffer.alloc(expected.length / 2))
  const result = base + 32
  const call = lifted ? api.laser_cs_lifted : api.laser_cs_hoisted
  assert.equal(call(...args, dst, result), 0)
  assert.equal(mem.readUInt32LE(result), expected.length / 2)
  assert.equal(mem.subarray(mem.readUInt32LE(dst), pos).toString('hex'), expected)
  n++
}
console.log(n)
