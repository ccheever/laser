import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const k = instance.exports
const [tag, count, hex] = readFileSync(new URL('vectors.txt',import.meta.url),'utf8')
  .split('\n').find(s=>s.startsWith('packed_large ')).split(' ')
const data = Buffer.from(hex,'hex')
const n = data.readUInt32LE()
assert.equal(n,300000)
assert.equal(data.length,Number(count)*29)
const base = k.__heap_base.value
const output = base+8
const words = base+32
k.memory.grow(Math.ceil((32+n*56)/65536))
const view = new DataView(k.memory.buffer)
view.setUint32(base,words,true)
view.setUint32(base+4,n*14,true)
for(let i=0;i<n;i++){
  view.setUint32(words+56*i,7*i,true)
  view.setUint32(words+56*i+4,1,true)
  view.setFloat32(words+56*i+8,i,true)
}
for(let i=0;i<data.length;i+=29){
  assert.equal(data.readUInt32LE(i),n)
  assert.equal(k.laser_gcx_curve_sample(0,base,data.readBigUInt64LE(i+4),output),0)
  assert.equal(view.getUint8(output+17),1)
  assert.equal(view.getUint8(output+16),data[i+28])
  for(let lane=0;lane<16;lane+=4)
    assert.equal(view.getUint32(output+lane,true),data.readUInt32LE(i+12+lane))
}
console.log(tag,n,data.length/29)
