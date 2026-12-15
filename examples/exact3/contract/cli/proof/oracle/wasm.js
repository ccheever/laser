const fs = require('node:fs')
const assert = require('node:assert/strict')
const moduleK = new WebAssembly.Module(fs.readFileSync('proof.wasm'))
const list = fs.readdirSync('cases').filter(s => s.endsWith('.in'))
for (const f of list) {
  const w = new WebAssembly.Instance(moduleK).exports
  const input = fs.readFileSync('cases/' + f)
  const expected = fs.readFileSync('cases/' + f.replace(/in$/, 'out'))
  const words = fs.readFileSync('cases/' + f.replace(/in$/, 'words'))
  const text = fs.readFileSync('cases/' + f.replace(/in$/, 'text'))
  const base = w.memory.grow(2 + Math.ceil((words.length + text.length + input.length + 4 * expected.length) / 65536)) * 65536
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
  const result = slice(Buffer.alloc(mode === '4' ? 8192 : expected.length, 0xcd))
  const ranges = []
  if (mode === '3') {
    for (let pos = 0; pos < expected.length;) {
      const split = pos + 8 + expected.readUInt32LE(pos)
      const end = split + expected.readUInt32LE(pos + 4)
      ranges.push(pos + 8, split, end)
      pos = end
    }
  }
  const info = slice(Buffer.alloc(mode === '3' ? 28 + 4 * ranges.length : 24), 4)
  const status = w.laser_cli_proof_render(mode === '4' ? 35 : 35 + Number(mode),
    slice(words, 8), slice(text), name, result, info, base)
  assert.equal(status, 0, f)
  const viewK = new DataView(w.memory.buffer)
  const answer = mode === '4' ? expected.subarray(12) : expected
  assert.equal(viewK.getBigInt64(base, true), BigInt(answer.length), f)
  assert.equal(viewK.getUint32(info + 8, true), mode === '4' ? -Number(expected.readBigInt64LE()) : 0, f)
  if (mode === '3') {
    assert.equal(viewK.getUint32(info + 32, true), ranges.length / 3, f)
    ranges.forEach((x, i) => assert.equal(viewK.getUint32(info + 36 + 4 * i, true), x, f))
  }
  if (mode === '4') assert.equal(viewK.getUint32(info + 28, true), expected.readUInt32LE(8), f)
  assert.deepEqual(Buffer.from(w.memory.buffer, result + 8, answer.length), answer, f)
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
