// Evaluate cases (name, words, hex data) read from a file on the committed
// K module and print one result per line: the return value, or "trap".
import {readFileSync} from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const heap=Number(k.__heap_base.value)
const cap=4096
const rows=readFileSync(process.argv[3],'utf8').split('\n').filter(Boolean)
const out=[]
for(const line of rows){
  const [name,words,bytes]=line.split('\t')
  const meta=words?words.split(',').map(Number):[]
  const source=Buffer.from(bytes,'hex')
  const data=heap+64+meta.length*4, dst=data+source.length
  const need=dst+cap
  if(k.memory.buffer.byteLength<need)k.memory.grow(Math.ceil((need-k.memory.buffer.byteLength)/65536))
  let mem=Buffer.from(k.memory.buffer)
  for(const [i,v] of [heap+64,meta.length,data,source.length,dst,cap].entries()) mem.writeUInt32LE(v,heap+i*4)
  meta.forEach((v,i)=>mem.writeUInt32LE(v>>>0,heap+64+i*4))
  source.copy(mem,data)
  try{
    k['laser_web_'+name](heap,heap+8,heap+16,heap+32)
    out.push(String(Number(Buffer.from(k.memory.buffer).readBigInt64LE(heap+32))))
  }catch(e){
    if(!(e instanceof WebAssembly.RuntimeError))throw e
    out.push('trap')
  }
}
console.log(out.join('\n'))
