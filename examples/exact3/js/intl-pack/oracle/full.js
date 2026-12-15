const fs = require("node:fs")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const ptr = w.memory.grow(36)*65536
const bytes = new Uint8Array(w.memory.buffer)
const words = new DataView(w.memory.buffer)
function view(off, at, size) {
  words.setUint32(ptr+off,ptr+at,true)
  words.setUint32(ptr+off+4,size,true)
  return ptr+off
}
const ids=view(40,2110000,10000), order=view(48,2150000,10000)
const keep = view(0,128,1024)
const dst = view(8,2048,2<<20)
const expectedFiles = fs.readFileSync("oracle/blobs.sha256","utf8").trim().split(/\s+/)
let checked = 0
for (const [i, digest] of expectedFiles.entries()){
  bytes.fill(0,ptr+128,ptr+1152)
  for(const tag of i==2||i==3?["und","en-US"]:["und"]){
    bytes.set(Buffer.from(tag),ptr+64)
    if(w.laser_jp_add(view(16,64,tag.length),keep,ptr+32)||words.getUint32(ptr+32,true))throw Error(tag)
  }
  if(w.laser_jp_build(i%2,i<2,i<2?-1:i<4?1:0,keep,ids,order,dst,ptr+32))throw Error("build")
  const n=words.getUint32(ptr+32,true)
  const expected=fs.readFileSync(process.argv[3]+"/"+i+".blob")
  if(require("node:crypto").createHash("sha256").update(expected).digest("hex")!==digest)throw Error("fixture "+i)
  if(!expected.equals(bytes.subarray(ptr+2048,ptr+2048+n)))throw Error(i+" "+n)
  checked++
}
console.log(checked)
