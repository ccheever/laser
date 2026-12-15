const fs = require('node:fs')
const assert = require('node:assert/strict')
const moduleK = new WebAssembly.Module(fs.readFileSync('proof.wasm'))
const list = fs.readdirSync('cases').filter(s => s.endsWith('.in'))
for (const f of list) {
  const w = new WebAssembly.Instance(moduleK).exports
  const input = fs.readFileSync('cases/' + f)
  const expected = fs.readFileSync('cases/' + f.replace(/in$/, 'out'))
  const base = w.memory.grow(2 + Math.ceil((input.length + expected.length) / 65536)) * 65536
  let next = base + 8
  function slice(bytes, width = 1) {
    const view = new DataView(w.memory.buffer)
    const at = next
    view.setUint32(at, at + 8, true)
    view.setUint32(at + 4, bytes.length / width, true)
    new Uint8Array(w.memory.buffer, at + 8, bytes.length).set(bytes)
    next = (at + 15 + bytes.length) & ~7
    return at
  }
  const p = slice(input)
  const name = slice(Buffer.from('app'))
  const dst = slice(Buffer.alloc(f.endsWith('.4.in') ? 8192 : expected.length, 0xab))
  const fault = slice(Buffer.alloc(4), 4)
  const mode = f.split('.').at(-2)
  const op = mode === '2' ? w.laser_cli_lean_components : w.laser_cli_emit_checked
  const code = mode === '3' ? w.laser_cli_shared_expressions(p, dst, fault, base) : op(p, name, dst, fault, base)
  assert.equal(code, 0, f)
  if (mode === '4') {
    const view = new DataView(w.memory.buffer)
    const refusal = view.getBigInt64(base, true)
    assert.equal(refusal, expected.readBigInt64LE(0), f)
    assert.equal(view.getUint32(fault + 8, true), expected.readUInt32LE(8), f)
    assert.equal(w.laser_cli_proof_diagnostic(refusal, name, dst, base), 0)
    assert.equal(view.getBigInt64(base, true), BigInt(expected.length - 12))
    assert.deepEqual(Buffer.from(w.memory.buffer, dst + 8, expected.length - 12), expected.subarray(12))
    continue
  }
  assert.equal(new DataView(w.memory.buffer).getBigInt64(base, true), BigInt(expected.length), f)
  assert.deepEqual(Buffer.from(w.memory.buffer, dst + 8, expected.length), expected, f)
}
assert(list.length > 0)
console.log('Wasm vectors', list.length)
