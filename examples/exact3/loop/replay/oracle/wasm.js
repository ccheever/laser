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
  const code = port['laser_lo_replay_' + name](...args, result)
  assert.equal(code, 0, name)
  if (size === 8) return bytes.readBigUInt64LE(result)
  return BigInt(bytes.readUIntLE(result, size))
}

function compare([tag, ...v]) {
  offset = base
  if (tag === 'resolve') {
    assert.equal(call(tag, 4, ...v[0]), v[1])
    return
  }
  assert.equal(tag, 'simulate')
  const [jobs, names, s, offsets, edges, seconds, early, workers, extra, trace, visits, answer] = v
  const n = seconds.length
  const zeros = (count, width) => slice(Array(count).fill(0n),width)
  const output = zeros(n * 3, 8), progress = zeros(4,8)
  const args = [slice(jobs,8),slice(names,8),text(s),slice(offsets,4),slice(edges,4),
    slice(seconds,8),slice(early,1),Number(workers),extra,true,zeros(n,1),zeros(n,4),
    zeros(n-1,4),zeros(n,8),output,progress]
  const code = call(tag,4,...args)
  assert.equal(code, answer.Err ? (answer.Err.startsWith('no job') ? 1n : 2n) : 0n)
  assert.equal(word(progress), visits)
  assert.equal(word(progress,1),BigInt(2*n*(n+edges.length)))
  assert.equal(word(progress,2),BigInt(trace.length/3))
  assert.equal(word(progress,3),answer.Ok || 0n)
  for (let i=0;i<trace.length;i++) assert.equal(word(output,i),trace[i])
  // Private preflight errors must leave the previous publication intact.
  if (n < 2 || n > 12) return
  function reject(slot, input, expected=4n) {
    const next = args.slice()
    next[slot]=input
    assert.equal(call(tag,4,...next),expected)
    assert.equal(word(progress),visits)
  }
  for (let slot of [0,3,5,6]) reject(slot,zeros(0,8))
  for (let slot=10;slot<16;slot++) reject(slot,zeros(0,8),3n)
  const malformed = (data,i,value,size=8) => {
    const copy=data.slice()
    copy[i]=value
    return slice(copy,size)
  }
  reject(6,malformed(early,0,2n,1))
  for (let i of [1,2]) reject(0,malformed(jobs,i,2n))
  for (let i of [7,8]) {
    reject(0,malformed(jobs,i,1n<<60n))
    reject(0,malformed(jobs,i,BigInt(names.length+1)))
  }
  reject(3,malformed(offsets,0,1n,4))
  reject(3,malformed(offsets,n,BigInt(edges.length+1),4))
  reject(3,malformed(offsets,1,0xffffffffn,4))
  if (names.length) reject(1,malformed(names,0,0xffffffffffffffffn))
}

let count=0
for (const line of fs.readFileSync(process.argv[3],'utf8').trim().split('\n')) {
  const [name,row]=JSON.parse(line, (_key,value,context) =>
    typeof value === 'number' ? BigInt(context.source) : value)
  try { compare(row) } catch (err) { console.error(name,row[0],count); throw err }
  count++
}
assert(count>0)
console.log(count)
