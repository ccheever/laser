const fs = require('node:fs')
const assert = require('node:assert/strict')
const path = process.env.S
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2] || path+'/model.wasm'))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const { memory, laser_model_run:run, __heap_base:heap } = new WebAssembly.Instance(mod).exports
memory.grow(64)
const bytes = Buffer.from(memory.buffer)
const h = (heap.value+7)&~7
const m = h+32, input = m+2097152, dst = input+262144
function slice(p, ptr, n) {
  bytes.writeUInt32LE(ptr,p)
  bytes.writeUInt32LE(n,p+4)
}
let count = 0
for(const [mode,press,session,code,text,answer] of JSON.parse(fs.readFileSync(path+'/vectors.json'))) {
  slice(h,m,262144)
  slice(h+8,input,bytes.write(text,input))
  slice(h+16,dst,262144)
  assert.equal(run(h,h+8,h+16,mode,BigInt(session),press,h+24),0)
  assert.equal(bytes.readUInt32LE(h+28),code,'status '+count)
  assert.equal(bytes.subarray(dst,dst+bytes.readUInt32LE(h+24)).toString(),answer,'case '+count)
  count++
}
console.log('wasm matched '+count+' vectors')
