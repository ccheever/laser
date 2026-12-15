const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function run(rows,text,checked=true,short=false) {
  const size=2+rows.length/2
  const r=ptr+8, t=r+8+rows.length*8, c=t+8+Math.ceil(text.length/8)*8
  const extra=c+8+8*(size+1)-api.memory.buffer.byteLength
  if(extra>0) api.memory.grow(Math.ceil(extra/65536))
  const b=Buffer.from(api.memory.buffer)
  for(const [at,n] of [[r,rows.length],[t,text.length],[c,size-Number(short)]]) {
    b.writeUInt32LE(at+8,at)
    b.writeUInt32LE(n,at+4)
  }
  rows.forEach((v,i)=>b.writeBigUInt64LE(v,r+8+i*8))
  text.copy(b,t+8)
  b.fill(33,c+8,c+8+(size+1)*8)
  assert.equal(api.laser_lo_units_rank(r,t,checked,c,ptr),0)
  const out=Buffer.from(api.memory.buffer)
  const cell=i=>out.readBigUInt64LE(c+8+i*8)
  const status=out.readUInt32LE(ptr)
  for(let i=short?0:size;i<=size;++i) assert.equal(cell(i),0x2121212121212121n)
  if (status) {
    for(let i=0;i<2;++i) assert.equal(cell(i),0x2121212121212121n)
  }
  return {cell,status}
}
function check(line) {
  const [rows,bytes,median,indices]=line.split('\t').map(s=>JSON.parse(s,(k,v,ctx)=>
    typeof v==='number'?BigInt(ctx.source):v))
  const text=Buffer.from(bytes.map(Number))
  const pair=i=>{
    const span=rows[Number(i)*2]
    const start=Number(span>>32n)
    return [text.subarray(start,start+Number(span&0xffffffffn)),rows[Number(i)*2+1]]
  }
  assert.equal(run(rows,text,true,true).status,1)
  const {status,cell}=run(rows,text)
  assert.equal(status,0)
  assert.equal(cell(0),BigInt(indices.length))
  assert.equal(cell(1),median)
  for(let j=0;j<indices.length;++j) assert.deepEqual(pair(cell(j+2)),pair(indices[j]))
}
// A mutated loop may stop making progress inside a Wasm call.
function replay() {
  const limit=[0n,0x8000000000000000n]
  assert.equal(run(limit,Buffer.alloc(0)).status,2)
  const wrap=run(limit,Buffer.alloc(0),false)
  assert.equal(wrap.status,0)
  assert.equal(wrap.cell(1),0n)
  let count=0
  for(const file of process.argv.slice(3)) {
    for(const line of fs.readFileSync(file,'utf8').trim().split('\n')) {
      check(line)
      count++
    }
  }
  assert(count>0)
  console.log(count)
}
require('node:vm').runInNewContext('replay()', {replay}, {timeout: 5000})
