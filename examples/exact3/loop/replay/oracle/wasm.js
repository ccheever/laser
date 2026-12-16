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

// A negative zero must precede a positive zero at a simultaneous
// completion. Compare the sign of the final reading as well as time.
function boundaries() {
  const negative = 1n<<63n
  const job = [0n,0n,0n,1n,2n,4n,4n,0n,0n]
  compare(['simulate', [...job,...job,...job], [], '', [0n,0n,0n,0n], [],
    [0n,negative,negative], [0n,0n], 18n, false,
    [2n,0n,negative,0n,negative,0n,1n,negative,negative], 8n, {Ok:negative}])
  // With 50 rows, 1 edge and one amplified admission the last
  // prerequisite probe costs exactly the remaining credit. The first
  // pending probe of the next round must be the denied visit.
  const f = 0x3ff0000000000000n
  const e = Array(49).fill(0n)
  e[0]=1n
  e[48]=1n
  compare(['simulate',Array(50).fill(job).flat(), [], '', [...Array(49).fill(0n),1n,1n],
    [49n],Array(50).fill(f),e,18n,true,[49n,0n,f,0n,0n,f],5101n,
    {Err:'5101 admission visits exceed the 5100 visit limit; repair the replay admission scan'}])
  // A candidate needing usize::MAX slots plus a holder of one slot
  // triggers the checked overflow status before a second admission.
  offset=base
  const simulator = job.slice()
  simulator[4]=0xffffffffffffffffn
  simulator[7]=1n
  const candidate=simulator.slice()
  candidate[3]=simulator[4]
  const zeros=(n,size)=>slice(Array(n).fill(0n),size)
  const progress=zeros(4,8)
  assert.equal(call('simulate',4,slice([...candidate,...simulator],8),slice([9n],8),
    text('simulator'),zeros(3,4),zeros(0,4),zeros(2,8),slice([1],1),2,false,true,
    zeros(2,1),zeros(2,4),zeros(2,4),zeros(2,8),zeros(6,8),progress),5n)
  assert.equal(word(progress,2),1n)
}
boundaries()

let count=0
for (const line of fs.readFileSync(process.argv[3],'utf8').trim().split('\n')) {
  const [name,row]=JSON.parse(line, (_key,value,context) =>
    typeof value === 'number' ? BigInt(context.source) : value)
  try { compare(row) } catch (err) { console.error(name,row[0],count); throw err }
  count++
}
assert(count>0)
console.log(count)
