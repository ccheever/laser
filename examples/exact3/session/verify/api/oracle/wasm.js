const fs = require('node:fs')
const load = name => fs.readFileSync(name,'utf8').trimEnd().split('\n')
const inputs = load(process.argv[2]||'cases.jsonl')
const answers = load(process.argv[3]||'answers.jsonl').map(x => JSON.parse(x))
const m = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('sv.wasm'))).exports
m.memory.grow(40)
const base = m.__heap_base.value
const bytes = Buffer.from(m.memory.buffer)
const input = base+128, store=input+65536, tmp=store+1048576, dst=tmp+65536
function slice(p,ptr,len) {
  bytes.writeUInt32LE(ptr,p)
  bytes.writeUInt32LE(len,p+4)
  return p
}
if (inputs.length!==answers.length) throw Error('case count')
inputs.forEach((s,i)=>{
  const n=bytes.write(s,input)
  const status=m.laser_sv_run(slice(base,input,n),slice(base+8,store,262144),
    slice(base+16,tmp,65536),slice(base+24,dst,65536),base+32)
  const length=Number(bytes.readBigUInt64LE(base+32))
  const got=length===0?null:bytes.toString('utf8',dst,dst+length-1)
  if (status || got!==answers[i]) throw Error(JSON.stringify({i,s,status,length,got,expected:answers[i]}))
})
console.log(inputs.length,'wasm comparisons')
