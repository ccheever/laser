const fs = require('fs')
const folder = process.argv[2]
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(folder+'/replay.wasm'))).exports
const input = fs.readFileSync(folder+'/packed.bin')
const start = (wasm.__heap_base.value+7)&~7
wasm.memory.grow(1024)
const ram = Buffer.from(wasm.memory.buffer)
let index=0, at=0, errors=0
while(at<input.length){
  const args=[]
  let pos=start+64
  for(let i=0;i<5;i++){
    const n=input.readUInt32LE(at)
    at+=4
    input.copy(ram,pos,at,at+n)
    at+=n
    args.push([pos,n])
    pos+=n
  }
  pos=(pos+7)&~7
  const p=[]
  for(const [ptr,len] of [...args,[pos,8000000],[pos+32000000,12000000]]){
    const desc=start+p.length*8
    ram.writeUInt32LE(ptr,desc)
    ram.writeUInt32LE(len,desc+4)
    p.push(desc)
  }
  const status=wasm.laser_fetch_replay(...p,start+56)
  const code=ram.readUInt32LE(start+56)
  if (status||code){
    console.log({index,status,code})
    errors++
  }
  index++
}
console.log({index,errors})
if(!index||errors) process.exitCode=1
