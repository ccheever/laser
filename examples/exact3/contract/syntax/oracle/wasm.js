const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync(process.argv[2] ?? "syntax.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const heap = api.memory.grow(1) * 65536
const data = new Uint8Array(api.memory.buffer)
const words = new Uint32Array(api.memory.buffer)
for (const [unit, expected] of [["px", 0], ["ch", 11], ["x", 0xffffffff], ["", 0xffffffff]]) {
  data.set(Buffer.from(unit), heap + 16)
  words[heap / 4] = heap + 16
  words[heap / 4 + 1] = unit.length
  assert.equal(api.laser_cs_known_unit_static(heap, heap + 8), 0)
  assert.equal(words[heap / 4 + 2], expected)
}
console.log("4 wasm unit queries passed")

const corpus = require("node:fs").readFileSync("cases.bin")
let cursor = 0
let cases = 0
let count = 0
function next() {
  const x = corpus.readUInt32LE(cursor)
  cursor += 4
  return x
}
while (cursor < corpus.length) {
  const n = next()
  const line = next(), col = next(), sid = next()
  const rows = next(), t = next(), e = next(), b = next()
  const src = corpus.subarray(cursor, cursor + n)
  cursor += n
  const buf = heap + 128
  const raw = buf + Math.ceil(n / 4) * 4
  const stack = raw + rows * 20
  const tokens = stack + (n+1)*4
  const capacity = (rows*4+3)*11
  const errors = tokens + capacity*4
  const text = errors + 140*4
  const need = text + n + 8192 - api.memory.buffer.byteLength
  if (need > 0) api.memory.grow(Math.ceil(need / 65536))
  const mem = Buffer.from(api.memory.buffer)
  mem.set(src, buf)
  new Uint32Array(api.memory.buffer, heap, 6).set([buf, n, raw, rows * 5, stack, n+1])
  assert.equal(api.laser_cs_scan_raw(heap, heap+8, heap+16, heap+32), 0)
  assert.equal(mem.readUInt32LE(heap + 32), 0)
  assert.equal(mem.readUInt32LE(heap + 40), rows)
  assert(mem.subarray(raw, stack).equals(corpus.subarray(cursor, cursor + rows*20)))
  cursor += rows*20
  new Uint32Array(api.memory.buffer, heap, 12).set([
    buf,n,raw,rows*5,tokens,capacity,errors,140,text,n+8192,stack,n+1
  ])
  assert.equal(api.laser_cs_lex(heap,line,col,sid,0,heap+8,heap+16,heap+24,heap+32,heap+40,heap+48),0)
  assert.deepEqual([...new Uint32Array(api.memory.buffer,heap+48,10)],
    [0,n,rows,t,e,b,0,capacity/11-t,20-e,n+8192-b])
  for (let i=0;i<t;i++) {
    for (let j=0;j<11;j++) {
      if (j!==5) assert.equal(mem.readUInt32LE(tokens+44*i+4*j), next())
    }
  }
  assert(mem.subarray(errors,errors+e*28).equals(corpus.subarray(cursor,cursor+e*28)))
  cursor+=e*28
  assert(mem.subarray(text,text+b).equals(corpus.subarray(cursor,cursor+b)))
  cursor+=b
  count += rows
  cases++
}
console.log(cases, "Wasm scans matched", count, "raw tokens")
