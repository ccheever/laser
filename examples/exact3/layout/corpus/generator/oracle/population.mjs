import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'

const expected = JSON.parse(readFileSync(process.argv[3], 'utf8'))
const mod = new WebAssembly.Module(readFileSync(process.argv[2]))
const {memory, laser_lc_generate_population: population} = new WebAssembly.Instance(mod).exports

// A Wasm slice argument points to [address, element count]. Keep the
// three maps, byte storage, output and every scratch column disjoint.
function reserve(words, bytes, slots) {
  const sizes = [[words,4],[words,4],[words,4],[words,4],[words,4],
    [words,1],[words*4,1],[bytes,1],[slots,8],[slots,8],[slots,8],[3,4]]
  const need = 128 + sizes.reduce((n,[len,width]) => n + len*width, 0)
  const start = memory.grow(Math.ceil(need/65536))*65536
  let next = start+128
  const view = new DataView(memory.buffer)
  const args = sizes.map(([len,width], i) => {
    const location = start+i*8
    view.setUint32(location,next,true)
    view.setUint32(location+4,len,true)
    next += len*width
    return location
  })
  return {args, status:start+96, result:next-12}
}

const {args,status,result} = reserve(32768,16*1024*1024,16384)
function run(id, set) {
  new Uint32Array(memory.buffer, result, 3).fill(0xffffffff)
  assert.equal(population(id,set,...args,status),0, 'K trap')
  return new DataView(memory.buffer).getInt32(status,true)
}
let matched = 0
for (const [id,set,answer] of expected) {
  assert.equal(run(id,set),0,`corpus ${id} set ${set}`)
  assert.deepEqual(Array.from(new Uint32Array(memory.buffer,result,3)),answer,`corpus ${id} set ${set}`)
  matched++
}
for (const [id,set] of [[14,0],[0,2],[0xffffffff,1]]) {
  assert.equal(run(id,set),-2)
  assert.deepEqual(Array.from(new Uint32Array(memory.buffer,result,3)),[0xffffffff,0xffffffff,0xffffffff])
}
console.log(matched)
