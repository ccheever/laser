import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const mod = new WebAssembly.Module(readFileSync(process.argv[2]))
const names = WebAssembly.Module.exports(mod).map(e=>e.name).filter(n=>n.startsWith('laser_test_ta_'))
assert.deepEqual(names.sort(), process.argv.slice(3).map(n=>'laser_'+n).sort())
for (const name of names) {
  const a = new WebAssembly.Instance(mod).exports
  const p = a.__heap_base.value
  a.memory.grow(8)
  assert.equal(a[name](p),0,name)
  assert.equal(new Uint8Array(a.memory.buffer,p,1)[0],1,name)
}
console.log(names.length)
