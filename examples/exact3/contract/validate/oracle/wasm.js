const fs = require('node:fs')
const p = process.argv[2]
const wasm = new WebAssembly.Module(fs.readFileSync(p + '.wasm'))
const m = new WebAssembly.Instance(wasm).exports
m.memory.grow(140)
const base = m.__heap_base.value
const bytes = Buffer.from(m.memory.buffer)
const slice = (i,len) => {
  const pos = base+8*i
  bytes.writeUInt32LE(base+128+1048576*i,pos)
  bytes.writeUInt32LE(len,pos+4)
  return pos
}
const count = p==='vl' ? 2 : 6
const args = Array.from({length:count},(_,i)=>slice(i+1,262144))
let i=0
for(const line of fs.readFileSync('vectors.txt','utf8').trimEnd().split('\n')){
  const [data,want]=line.split(' ').map(s=>Buffer.from(s,'hex'))
  data.copy(bytes,base+128)
  if(p==='cc')bytes.fill(0,base+128+1048576*5,base+128+1048576*5+8)
  const status=m['laser_'+p+'_run'](slice(0,data.length),...args,base+64)
  const size=bytes.readUInt32LE(base+64)
  const start=base+128+1048576*count
  if(status || !bytes.subarray(start,start+size).equals(want||Buffer.alloc(0)))throw Error(JSON.stringify({i,status,size}))
  i++
}
console.log(i,'Wasm vectors')
