const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
let count = 0
for (const line of fs.readFileSync(process.argv[3], 'utf8').trim().split('\n')) {
  const [kind, value, ...other] = JSON.parse(line)
  const expected = Number(other.pop())
  const bytes = Buffer.from(value)
  const extra = ptr + 16 + bytes.length - api.memory.buffer.byteLength
  if (extra > 0) api.memory.grow(Math.ceil(extra / 65536))
  const b = Buffer.from(api.memory.buffer)
  b.writeUInt32LE(0xffffffff, ptr)
  b.writeUInt32LE(ptr + 16, ptr + 8)
  b.writeUInt32LE(bytes.length, ptr + 12)
  bytes.copy(b, ptr + 16)
  const name = {scrub: 'scrubbed', reason: 'reason', tail: 'tail'}[kind]
  assert(name)
  assert.equal(api['laser_lo_process_' + name](ptr + 8, ...other.map(BigInt), ptr), 0)
  const view = Buffer.from(api.memory.buffer)
  assert.equal(view.readUIntLE(ptr, kind === 'scrub' ? 1 : 4), expected, line)
  count++
}
assert(count > 0)
console.log(count)
