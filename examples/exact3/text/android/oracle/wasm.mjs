import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
const root=process.argv[2]
const code=new WebAssembly.Module(readFileSync(root+'/trace.wasm'))
const audit=new WebAssembly.Instance(code).exports
const result=audit.__heap_base.value
audit.memory.grow(8)
assert.equal(audit.laser_ta_audit(result),0)
assert.equal(new Uint32Array(audit.memory.buffer,result,1)[0],0)
let count=0
for(const name of process.argv.slice(3)){
  const a=new WebAssembly.Instance(code).exports
  const base=a.__heap_base.value
  const data=readFileSync(name)
  a.memory.grow(Math.ceil((data.length+32)/65536)+8)
  new Uint32Array(a.memory.buffer,base,2).set([base+32,data.length])
  new Uint8Array(a.memory.buffer,base+32,data.length).set(data)
  assert.equal(a.laser_ta_trace(base,base+8),0,name)
  assert.equal(new Uint32Array(a.memory.buffer,base+8,1)[0],0,name)
  count++
}
console.log(count)
