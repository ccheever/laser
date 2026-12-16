const fs = require("node:fs")
const exportsK = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
// Only the changed call graph has new export names. Use one fresh
// instance per edit, including the unmodified positive control.
const w = {...exportsK}
if (process.argv[4]) {
  const name = "laser_" + process.argv[4]
  let replaced = 0
  for (const [key, fn] of Object.entries(exportsK)) {
    if (!key.startsWith(name)) continue
    const original = "laser_" + key.slice(name.length)
    if (typeof w[original] !== "function") throw Error("missing original " + original)
    w[original] = fn
    replaced++
  }
  if (!replaced) throw Error("missing mutation " + name)
}
const ptr=w.memory.grow(1)*65536
// Directory counts and byte lengths from the pinned provider export.
const expectedSizes = [
  [545, 34929, 32+2*(561784+3395519)],
  [545, 285, 32+2*(4952+1404156)],
]
function size(field) {
  const values=[0,1].map(coll=>{
    if(w.laser_jp_workspace(coll,field,ptr+32))throw Error("workspace")
    const n=new DataView(w.memory.buffer).getUint32(ptr+32,true)
    if(n!==expectedSizes[coll][field])throw Error("workspace "+coll+" "+field+" "+n)
    return n
  })
  return Math.max(...values)
}
const locales=size(0), slots=size(1), limit=size(2)
const base=Math.ceil((128+locales)/8)*8
const data=base+12*slots
w.memory.grow(Math.ceil((data+limit)/65536))
const bytes = new Uint8Array(w.memory.buffer)
const words = new DataView(w.memory.buffer)
function view(off, at, size) {
  words.setUint32(ptr+off,ptr+at,true)
  words.setUint32(ptr+off+4,size,true)
  return ptr+off
}
const ids=view(40,base,slots), order=view(48,base+4*slots,2*slots)
const keep = view(0,128,locales)
const dst = view(8,data,limit)
const expectedFiles = fs.readFileSync("oracle/blobs.sha256","utf8").trim().split(/\s+/)
let checked = 0
for (const [i, digest] of expectedFiles.entries()){
  bytes.fill(0,ptr+128,ptr+128+locales)
  for(const tag of i==2||i==3?["und","en-US"]:["und"]){
    bytes.set(Buffer.from(tag),ptr+64)
    if(w.laser_jp_add(view(16,64,tag.length),keep,ptr+32)||words.getUint32(ptr+32,true))throw Error(tag)
  }
  if(w.laser_jp_build(i%2,i<2,i<2?-1:i<4?1:0,keep,ids,order,dst,ptr+32))throw Error("build")
  const n=words.getUint32(ptr+32,true)
  const expected=fs.readFileSync(process.argv[3]+"/"+i+".blob")
  if(require("node:crypto").createHash("sha256").update(expected).digest("hex")!==digest)throw Error("fixture "+i)
  if(!expected.equals(bytes.subarray(ptr+data,ptr+data+n)))throw Error(i+" "+n)
  checked++
}
console.log(checked)
