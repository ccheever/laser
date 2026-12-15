import { readFileSync } from 'node:fs'
import { gunzipSync } from 'node:zlib'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const rows=['fixtures','matrix'].flatMap(name=>JSON.parse(gunzipSync(readFileSync('oracle/'+name+'.json.gz'))))
const base=Number(k.__heap_base.value)
const result=base+96
for (const [op,flags,strings,answer] of rows) {
  if(op==='inspector')flags.length=0
  const data=strings.map(x=>Buffer.from(x))
  const want=Buffer.from(answer.Ok??answer.Err)
  const size=512+Math.max(want.length,...data.map(x=>x.length))
  const end=base+256+size*3+data.reduce((v,b)=>v+2*b.length+4,0)
  if(end>k.memory.buffer.byteLength) k.memory.grow(Math.ceil((end-k.memory.buffer.byteLength)/65536))
  const mem=Buffer.from(k.memory.buffer)
  let descriptor=base, cursor=base+128
  function span(b,width=1){
    const addr=descriptor
    descriptor+=8
    cursor=Math.ceil(cursor/width)*width
    mem.writeUInt32LE(cursor,addr)
    mem.writeUInt32LE(b.length/width,addr+4)
    b.copy(mem,cursor)
    cursor+=b.length
    return addr
  }
  let args
  if(op==='request'){
    const names=data.slice(2)
    const ends=Buffer.alloc(4*names.length)
    let offset=0
    names.forEach((b,i)=>ends.writeUInt32LE(offset+=b.length,i*4))
    args=[span(data[0]),span(data[1]),span(Buffer.concat(names)),span(ends,4),...flags,span(Buffer.alloc(size))]
  }else{
    const fields=data.map(x=>span(x))
    args=op==='gate'||op==='local_rows'?[...flags,...fields]:[...fields,...flags]
  }
  const out=cursor
  const dst=span(Buffer.alloc(size,0xa5))
  if(op!=='delivery')args.push(dst)
  assert.equal(k['laser_web_mutation_'+op](...args,result),0,op)
  if(answer.Err!==undefined){
    const code=mem.readBigInt64LE(result)
    assert.ok(code<=-10n,op)
    assert.equal(k.laser_web_mutation_error(code,dst,result),0)
  }
  assert.equal(Number(mem.readBigInt64LE(result)),want.length,op)
  assert.ok(mem.subarray(out,out+want.length).equals(want),op)
}
console.log(rows.length)
