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
const ptr = w.memory.grow(20)*65536
const bytes = new Uint8Array(w.memory.buffer)
const words = new DataView(w.memory.buffer)
function view(off, at, size) {
  words.setUint32(ptr+off,ptr+at,true)
  words.setUint32(ptr+off+4,size,true)
  return ptr+off
}
function message(off, at, text) {
  const b = Buffer.from(text)
  if (b.length>512) throw Error("oversized fixture")
  bytes.set(b,ptr+at)
  return view(off,at,b.length)
}
const table=view(8,512,1024),state=view(16,5000,836),keys=view(24,9000,4096)
const key=view(32,14000,512),chars=view(40,15000,256),left=view(48,17000,512),right=view(56,22000,512)
const result=ptr+128
const get=()=>words.getUint32(result,true)
let blob, n=0
const lines=fs.readFileSync("oracle/native.txt","utf8").trim().split("\n")
for(const line of lines){
  const m=line.match(/^(".*?") (\d) (true|false) (".*?") (".*?") (.*) (\d+) (\d+)$/)
  if(!m)throw Error(line)
  const [,tag,s,num,a,b,expected,builds,count]=m
  // The second Rust catalogue begins with the seeded 50 + 500 burst.
  if(n===0 || n===lines.length-550){
    const data=fs.readFileSync(process.argv[3]+(n?"/en.blob":"/all.blob"))
    bytes.set(data,ptr+32768)
    blob=view(0,32768,data.length)
    bytes.fill(0,ptr+512,ptr+14000)
    if(w.laser_jc_open(blob,table,result)||get()) throw Error("open")
  }
  if(w.laser_jc_prepare(blob,table,message(64,27000,parse(tag)),+s+(num==="true"?4:0),state,keys,key,result))throw Error(line)
  const slot=get()
  if(expected.startsWith("Err")){
    if(slot>4||slot===0)throw Error(line)
  }else{
    if(w.laser_jc_compare(blob,table,state,slot,message(72,28000,parse(a)),message(80,29000,parse(b)),chars,left,right,result))throw Error(line)
    if(["","Ok(Less)","Ok(Equal)","Ok(Greater)"][get()]!==expected)throw Error(line)
  }
  if(w.laser_jc_builds(state,result)||get()!==+builds||w.laser_jc_length(state,result)||get()!==+count)throw Error(line)
  n++
}
console.log(n)
function parse(s) {
  return JSON.parse(s.replace(/\\u\{([a-f0-9]+)\}/g, (_,hex)=>String.fromCodePoint(parseInt(hex,16))))
}
