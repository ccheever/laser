import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const load = name => new WebAssembly.Module(readFileSync(name+'.wasm'))
const k = new WebAssembly.Instance(load('views')).exports
const ptr = k.memory.grow(1)*65536
function run(module, input) {
  let text = null
  const rust = new WebAssembly.Instance(module, {env: {
    message(at, n) {
      text = new TextDecoder().decode(new Uint8Array(rust.exports.memory.buffer,at,n))
    },
    reason(...args) {
      assert.equal(k.laser_gc_views_lens(...args,ptr),0)
      return new DataView(k.memory.buffer).getUint32(ptr,true)
    }
  }})
  try { rust.exports.check(...input) }
  catch (e) {
    if (!(e instanceof WebAssembly.RuntimeError) || !text) throw e
  }
  return text
}
const inputs = [
  [0,1,0,0,0], [1,1,1,0,0],
  [0,0,0,0,0], [1,Math.PI,0,0,0], [1,1,0,0,0],
  [0,1,0,Infinity,0], [1,1,1,0,NaN], [0,NaN,0,Infinity,NaN]
]
for (const mode of ['release','debug']) {
  const oracle = load('original-'+mode), adapter = load('adapter-'+mode)
  let valid=0, refused=0
  for (const input of inputs) {
    const expected = run(oracle,input)
    if (expected===null) valid++
    else {
      if (mode==='release') assert.equal(expected,'E0001')
      else assert.match(expected,/^lens .*: use /)
      refused++
    }
    assert.equal(run(adapter,input),expected)
  }
  assert.ok(valid && refused)
  console.log(mode,valid,refused)
}
