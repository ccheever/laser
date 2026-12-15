import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync('tests.wasm'))
const e=instance.exports
const pos=e.__heap_base.value
e.memory.grow(1)
const dst=new Uint32Array(e.memory.buffer,pos,1)
let n=0
for (const [name,expected] of JSON.parse(readFileSync('exports.json','utf8'))) {
  dst[0]=0
  assert.equal(e['laser_'+name](pos),0,'trap in '+name)
  assert.equal(dst[0],expected,name)
  n++
}
console.log(n)
