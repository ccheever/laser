// Invoke K test bodies compiled as ordinary ABI exports. Report a trap or
// false result as a failed case and a missing export as a harness error.
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const tests=Object.keys(k).filter(s=>s.startsWith('laser_test_web_'))
assert.equal(tests.length, Number(process.argv[3]))
assert.ok(tests.length)
const out=Number(k.__heap_base.value)
if(out+8>k.memory.buffer.byteLength)k.memory.grow(1)
let passed=0
for(const name of tests){
  new DataView(k.memory.buffer).setUint8(out,0)
  let status
  try{status=k[name](out)}
  catch(error){
    if(!(error instanceof WebAssembly.RuntimeError))throw error
    status=String(error)
  }
  if(status!==0 || new DataView(k.memory.buffer).getUint8(out)!==1){
    console.log(JSON.stringify({ok:false,passed,name,status}))
    process.exit(0)
  }
  passed++
}
console.log(JSON.stringify({ok:true,passed}))
