const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
let count = 0

function check(name, inputs, params, expected) {
  const values = inputs.map(v => Buffer.from(v))
  const output = Buffer.from(expected)
  const extra = ptr + 64 + values.reduce((n, v) => n + v.length, 0) +
                output.length - api.memory.buffer.byteLength
  if (extra > 0) api.memory.grow(Math.ceil(extra / 65536))
  const b = Buffer.from(api.memory.buffer)
  let at = ptr + 8
  const args = values.map(v => {
    const p = at
    b.writeUInt32LE(p + 8, p)
    b.writeUInt32LE(v.length, p + 4)
    v.copy(b, p + 8)
    at += 8 + Math.ceil(v.length / 8) * 8
    return p
  })
  b.writeUInt32LE(at + 8, at)
  b.writeUInt32LE(output.length, at + 4)
  b.fill(0x99, at + 8, at + 9 + output.length)
  assert.equal(api['laser_lo_process_' + name](...args, ...params, at, ptr), 0)
  assert.equal(b.readBigUInt64LE(ptr), BigInt(output.length))
  assert.deepEqual(b.subarray(at + 8, at + 8 + output.length), output)
  assert.equal(b[at + 8 + output.length], 0x99)
  count++
}

for (const line of fs.readFileSync(process.argv[3], 'utf8').trim().split('\n')) {
  const [kind, value, a, b, success, result] = JSON.parse(line)
  if (kind === 'lossy') check('lossy', [a], [], b)
  if (kind === 'io') check('io_error', ['open command log', value], [false, false, 0n], a)
  if (kind === 'shell') {
    check('shell', [value], [], a)
    check('capture_text', [a, b], [success, false], result)
  }
}
assert(count >= 17)
console.log(count)
