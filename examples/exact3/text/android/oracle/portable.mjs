import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'

const {instance:{exports:a}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base=a.__heap_base.value
a.memory.grow(16)
const input=base+256
const output=input+262144
const ret=base+32
function view(off,ptr,len) {
  new Uint32Array(a.memory.buffer,base+off,2).set([ptr,len])
  return base+off
}
const count=()=>new Uint32Array(a.memory.buffer,ret,1)[0]
const rows=name=>readFileSync('oracle/'+name+'.jsonl','utf8').trim().split('\n').map(JSON.parse)
let clusters=0,wires=0
for(const [rtl,v,w] of rows('clusters')){
  new Uint32Array(a.memory.buffer,input,v.length).set(v)
  assert.equal(a.laser_ta_monotone(view(0,input,v.length),Number(rtl),ret),0)
  assert.equal(count(),w.length)
  assert.deepEqual([...new Uint32Array(a.memory.buffer,input,v.length)],w)
  ++clusters
}
for(const [kind,n,head,w] of rows('fixtures')){
  if(kind!==0)continue
  const bytes=new Uint8Array(a.memory.buffer,input,n)
  bytes.fill(0)
  bytes.set(head)
  assert.equal(a.laser_ta_wire(view(0,input,n),view(8,output,1024),ret),0)
  const r=new Uint32Array(a.memory.buffer,output,count())
  const got=r.length?[r[0]]:[]
  for(let p=1;p<r.length;p+=7){
    got.push(r[p],...r.slice(p+3,p+7),r[p+2],...new Uint8Array(a.memory.buffer,input+r[p+1],r[p+2]))
  }
  assert.deepEqual(got,w)
  ++wires
}
console.log(JSON.stringify({clusters,wires}))
