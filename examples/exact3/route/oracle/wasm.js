const fs = require('node:fs')
const assert = require('node:assert/strict')
const dir = process.env.S
const mod = new WebAssembly.Module(fs.readFileSync(dir+'/route.wasm'))
const k = new WebAssembly.Instance(mod).exports
const base = k.__heap_base.value
k.memory.grow(650)
const bytes = Buffer.from(k.memory.buffer)
const input = base + 32, output = input + 2**21, region = output + 2**21
for (const [offset, ptr, len] of [[8,output,2**21],[16,region,2**23]]) {
  bytes.writeUInt32LE(ptr, base+offset)
  bytes.writeUInt32LE(len, base+offset+4)
}
let count = 0
for (const row of fs.readFileSync(dir+'/pairs.jsonl','utf8').trim().split('\n')) {
  const [source,expected] = JSON.parse(row)
  assert(Buffer.byteLength(source)<2**21)
  bytes.writeUInt32LE(input,base)
  bytes.writeUInt32LE(bytes.write(source,input),base+4)
  assert.equal(k.laser_route_run(base,base+8,base+16,base+24),0)
  assert.equal(bytes.toString('utf8',output,output+bytes.readUInt32LE(base+24)),expected)
  count++
}
console.log(count,'Wasm32 responses matched byte for byte')
