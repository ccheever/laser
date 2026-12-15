const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(mod).length, 0)
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function compare(kind, input, expected) {
  let args
  let width = 1
  let fn = kind
  if (kind === 'gate') {
    args = [input === null ? 0 : input ? 2 : 1]
  } else if (kind === 'hourly_host') {
    args = [Number(input ?? 0xffffffff)]
    width = 4
  } else if (kind === 'price' || kind === 'hard_over') {
    const [value,budget,...rest] = input
    args = [value !== null,value ?? 0n,budget ?? 0n,...rest]
    if (kind === 'price') {
      fn = 'price_value'
      width = 8
    }
  } else {
    const s = Buffer.from(input)
    const end = ptr+16+s.length
    if (end > api.memory.buffer.byteLength)
      api.memory.grow(Math.ceil((end-api.memory.buffer.byteLength)/65536))
    const b = Buffer.from(api.memory.buffer)
    b.writeUInt32LE(ptr+16,ptr+8)
    b.writeUInt32LE(s.length,ptr+12)
    s.copy(b,ptr+16)
    args = [ptr+8]
    if (kind === 'file_unit') {
      fn = 'file'
      width = 4
      expected = expected === null ? 0xffffffffn : BigInt(Buffer.byteLength(expected))
    }
    if (kind === 'read_only_prepare') fn = 'prepare'
  }
  assert.equal(api['laser_lo_units_'+fn](...args,ptr),0)
  const b = Buffer.from(api.memory.buffer)
  const got = width === 8 ? b.readBigUInt64LE(ptr) : BigInt(b.readUIntLE(ptr,width))
  assert.equal(got,BigInt(expected))
}
let n = 0
for (const path of process.argv.slice(3)) {
  for (const line of fs.readFileSync(path,'utf8').trim().split('\n')) {
    const row = JSON.parse(line, (k,v,c) => typeof v === 'number' ? BigInt(c.source) : v)
    try { compare(...row) } catch(e) { console.error(line); throw e }
    n++
  }
}
assert(n > 0)
console.log(n)
