const fs=require('node:fs'), assert=require('node:assert/strict')
const m=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[3]||(process.argv.length>2?'mutant.wasm':'ca.wasm')))).exports
const base=m.memory.grow(256)*65536, mem=Buffer.from(m.memory.buffer)
function slice(off,p,n) {
  mem.writeUInt32LE(base+p,base+off)
  mem.writeUInt32LE(n,base+off+4)
  return base+off
}
let count=0
for(const line of fs.readFileSync(process.argv[4]||'vectors','utf8').trim().split('\n')){
  const [op,x,y]=line.split(':'), input=Buffer.from(x,'hex')
  assert(input.length<3999936)
  input.copy(mem,base+64)
  mem.fill(0,base+4000000,base+4000000+input.length*8)
  mem[base+12000000]=0
  const status=(m.laser_ca_run||m.laser_ca_replay)(+op+1000*Number(process.argv[2]||0),slice(0,64,input.length),slice(8,4000000,2000000),slice(16,12000000,4000000),base+24)
  assert.equal(status,0,'trap '+count)
  const n=mem.readUInt32LE(base+24)
  const actual=mem.subarray(base+12000000,base+12000000+Math.min(n,8192))
  if (n!==y.length/2 || actual.toString('hex')!==y) {
    console.error(count,op,n,actual.toString().slice(0,1100),Buffer.from(y,'hex').toString().slice(0,1100))
    console.error('MISMATCH',count,op)
    process.exit(1)
  }
  count++
}
console.log(count,'wasm passes')
