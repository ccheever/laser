import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance: {exports: k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base = Number(k.__heap_base.value)
k.memory.grow(1)
const data = new Uint8Array(k.memory.buffer)
const tests = Object.keys(k).filter(s => s.startsWith('laser_test_motion_'))
assert(tests.length > 0)
for (const name of tests) {
  data[base] = 0
  assert.equal(k[name](base), 0, name)
  assert.equal(data[base], 1, name)
}

// Exercise both limbs with nonzero upper words independently of libm.
const view = new DataView(k.memory.buffer)
let seed = 71909n
const next = () => seed = BigInt.asUintN(64, seed*6364136223846793005n + 1n)
let wide_products = 0
for (let i = 0; i < 1024; i++) {
  const a = next(), ah = next(), b = next(), bh = next()
  const result = (a + (ah<<64n)) * (b + (bh<<64n))
  assert.equal(k.laser_motion_product_low(a,b,base),0)
  assert.equal(k.laser_motion_product_high(a,ah,b,bh,base+8),0)
  assert.equal(view.getBigUint64(base,true),BigInt.asUintN(64,result))
  assert.equal(view.getBigUint64(base+8,true),BigInt.asUintN(64,result>>64n))
  wide_products++
}
console.log(JSON.stringify({tests, wide_products}))
