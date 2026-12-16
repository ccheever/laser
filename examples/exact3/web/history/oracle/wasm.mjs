import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const heap=Number(k.__heap_base.value)
let count=0
const lines=['vectors','refusals','checked'].flatMap(name=>readFileSync('oracle/'+name+'.tsv','utf8').split('\n').filter(Boolean))
// Reserve the entire host slice region before any K arena grows beyond it.
const max=lines.reduce((n,row)=>Math.max(n,heap+128+4*row.length),0)
if(max>k.memory.buffer.byteLength)k.memory.grow(Math.ceil((max-k.memory.buffer.byteLength)/65536))
for(const line of lines){
  const [name,words,bytes,expected]=line.split('\t')
  const meta=words?words.split(',').map(Number):[]
  const source=Buffer.from(bytes,'hex')
  const refused=expected.startsWith('-')
  const want=Buffer.from(refused?'':expected,'hex')
  const data=heap+64+meta.length*4
  const dst=data+source.length
  const need=dst+want.length+1
  if(k.memory.buffer.byteLength<need)k.memory.grow(Math.ceil((need-k.memory.buffer.byteLength)/65536))
  let mem=Buffer.from(k.memory.buffer)
  for(const [index,v] of [heap+64,meta.length,data,source.length,dst,want.length].entries()){
    mem.writeUInt32LE(v,heap+index*4)
  }
  meta.forEach((v,i)=>mem.writeUInt32LE(v,heap+64+i*4))
  source.copy(mem,data)
  mem.fill(0xa5,dst,need)
  const entry=k['laser_web_'+name]
  assert.equal(entry(heap,heap+8,heap+16,heap+32),0,name)
  mem=Buffer.from(k.memory.buffer)
  assert.equal(Number(mem.readBigInt64LE(heap+32)),refused?Number(expected):want.length,name+' '+count)
  assert.ok(mem.subarray(dst,need-1).equals(want),name+' '+count)
  assert.equal(mem[need-1],0xa5)
  count++
}
console.log(count)
