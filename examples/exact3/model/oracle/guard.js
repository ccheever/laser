const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const result = api.__heap_base.value
api.memory.grow(1)
const test = Object.keys(api).filter(name=>name.startsWith('laser_test_model_'))
assert.equal(test.length,9)
for(const name of test) {
  assert.equal(api[name](result),0,name+' trap')
  assert.equal(new Uint8Array(api.memory.buffer)[result],1,name)
}
// The mutator records the line, without a column for repeated comparisons.
// Test every equality on the U+20xx whitespace line and a nearby non-space.
api.memory.grow(2)
const b = Buffer.from(api.memory.buffer)
const arena=result+32, data=arena+8192, dst=data+128
for(const cp of [0x2001,0x200b,0x2028,0x2029,0x202f]) {
  const size=b.write('retire'+String.fromCodePoint(cp)+'3',data)
  for(const [i,v] of [arena,1024,data,size,dst,512].entries())b.writeUInt32LE(v,result+4*i)
  assert.equal(api.laser_model_run(result,result+8,result+16,5,100n,0,result+24),0)
  assert.equal(b.readUInt32LE(result+28)===0,cp!==0x200b)
}
