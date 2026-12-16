// Feed the production wasm ABI directly. Parse integer tokens before JS can
// round a binary64 payload, a limit or a packed offset.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(mod).length, 0)
const port = new WebAssembly.Instance(mod).exports
const base = port.memory.grow(1) * 65536
let offset
let bytes = Buffer.from(port.memory.buffer)

function alloc(n) {
  const pos = offset
  offset += 8 * Math.ceil(n / 8)
  if (offset > bytes.length) {
    port.memory.grow(Math.ceil((offset - bytes.length) / 65536))
    bytes = Buffer.from(port.memory.buffer)
  }
  return pos
}

function slice(data, size) {
  const descriptor = alloc(8)
  const p = alloc(size * data.length)
  bytes.writeUInt32LE(p, descriptor)
  bytes.writeUInt32LE(data.length, descriptor + 4)
  for (let i = 0; i < data.length; i++) {
    if (size === 8) bytes.writeBigUInt64LE(data[i], p + i*8)
    else bytes.writeUIntLE(Number(data[i]), p + i*size, size)
  }
  return descriptor
}

const text = s => slice(Buffer.from(s), 1)
const word = (descriptor, i=0) => bytes.readBigUInt64LE(bytes.readUInt32LE(descriptor) + i*8)
function call(name, size, ...args) {
  const result = alloc(8)
  bytes.fill(255, result, result+8)
  const code = port['laser_lo_queue_' + name](...args, result)
  assert.equal(code, 0, name)
  if (size === 8) return bytes.readBigUInt64LE(result)
  return BigInt(bytes.readUIntLE(result, size))
}

function vectors(file) {
  return fs.readFileSync(file,'utf8').trim().split('\n').map(JSON.parse)
}
let cases = 0
for (const [s, expected] of vectors('oracle/kinds.jsonl')) {
  offset = base
  assert.equal(call('kind',4,text(s)),BigInt(expected))
  cases++
}
for (const [parts, reason] of vectors('oracle/union.jsonl')) {
  offset = base
  const output = slice(Buffer.alloc(512),1)
  const ends = [1,2,3].map(n=>Buffer.byteLength(parts.slice(0,n).join('')))
  const n = call('union',8,text(parts.join('')),...ends,output)
  assert.equal(n,BigInt(Buffer.byteLength(reason)))
  const p = bytes.readUInt32LE(output)
  assert.equal(bytes.toString('utf8',p,p+Number(n)),reason)
  cases++
}
console.log(cases)

let runs=0
for (const [name, fn] of Object.entries(port)) {
  if (!name.startsWith('laser_test_lo_queue_')) continue
  offset=base
  const result=alloc(8)
  bytes.fill(0,result,result+8)
  assert.equal(fn(result),0,name)
  assert.equal(bytes[result],1,name)
  runs++
}
if (process.argv[3]) assert.equal(runs,Number(process.argv[3]))
