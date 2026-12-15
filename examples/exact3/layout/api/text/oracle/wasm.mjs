import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const base = api.__heap_base.value
api.memory.grow(5)
const mem = new Uint32Array(api.memory.buffer, base)
const bytes = new Uint8Array(api.memory.buffer, base)
const result = base + 64
function view(i, at, n) {
  mem.set([base + 4 * at, n], 2 * i)
  return base + i * 8
}
const rows = readFileSync('oracle/vectors.jsonl', 'utf8').trim().split('\n')
for (const raw of rows) {
  const d = JSON.parse(raw)
  mem.fill(0)
  if (Array.isArray(d[0])) {
    const [v, text, expected] = d
    mem.set(v, 32)
    bytes.set(text, 512)
    bytes.fill(1, 1200, 1232)
    assert.equal(api.laser_la_text_call(view(0,32,v.length), view(1,128,text.length),
      view(2,192,64), view(3,300,64),result),0)
    assert.deepEqual(Array.from(v[0]===12 ? bytes.slice(1200,1200+mem[16]) : mem.slice(192,192+mem[16])),expected)
    if (v[0]===8) assert.ok(bytes.slice(1200,1200+2*expected[2]).every(x=>x===0))
  } else if (Array.isArray(d)) {
    mem.set(d.slice(0,4),32)
    assert.equal(api.laser_la_text_line_value(0,view(0,32,4),view(1,40,4),result),0)
    assert.deepEqual(Array.from(mem.slice(40,44),x=>x|0),d.slice(4))
  } else {
    const hash=BigInt(raw.match(/"hash":(\d+)/)[1])
    const data=view(0,128,d.data.length)
    const s=view(1,32,22)
    const store=view(2,20000,50000)
    const tree=view(3,64,64)
    mem.set(d.data,128)
    mem[37]=d.n
    assert.equal(api.laser_la_text_hash(1,s,data,result),0)
    assert.equal(new DataView(api.memory.buffer).getBigUint64(result,true),hash)
    let offset=0
    for (let j=0;j<3;j++) {
      assert.equal(api.laser_la_text_offer(store,data,d.n,hash,Number(j===1),s,result),0)
      assert.equal(bytes[64],1)
      while(true) {
        assert.ok(offset<d.trace.length)
        mem[51]=d.units
        mem[52]=0
        assert.equal(api.laser_la_text_poll(tree,store,s,8n,result),0)
        const status=mem[16]
        assert.ok(status<=2)
        assert.deepEqual([mem[51],mem[52],status===0?0xffffffff:mem[53]],d.trace.slice(offset,offset+3))
        offset+=3
        if(status!==0) break
      }
    }
    assert.equal(offset,d.trace.length)
    for(let i=0;i<3;i++) {
      assert.equal(api.laser_la_text_line_op(3,0,tree,store,s,result),0)
      assert.equal(mem[16],i===2 && d.n>8 ? 1 : 0)
    }
  }
}
console.log(rows.length)
if (process.argv[3]) {
  const tests = Object.keys(api).filter(name => name.startsWith('laser_test_la_'))
  assert.equal(tests.length, Number(process.argv[3]))
  for (const name of tests) {
    bytes[64] = 0
    assert.equal(api[name](result), 0, name)
    assert.equal(bytes[64], 1, name)
  }
}
