import {readFileSync} from "node:fs"
const file=readFileSync(process.env.S+"/suite.wasm")
const {instance:{exports:e}}=await WebAssembly.instantiate(file)
const ptr=e.memory.buffer.byteLength
if (ptr < 8388608) throw Error("Wasm link omitted the 8 MiB stack")
e.memory.grow(1)
const result=new Uint8Array(e.memory.buffer,ptr)
const tests=Object.keys(e).filter(k=>k.startsWith("laser_test_ga_"))
if (!tests.length) throw Error("no tests")
for(const name of tests){
  result[0]=0
  const status=e[name](ptr)
  if(status || result[0]!==1) throw Error(name+" status "+status+" value "+result[0])
}
console.log("wasm32",tests.length,"passed")
const expected=readFileSync(process.env.S+"/digests","utf8").split(" ")
for(const [i,name] of ["laser_ga_audio_digest","laser_ga_audio_heard_digest"].entries()){
  const status=e[name](ptr)
  const value=new DataView(e.memory.buffer).getBigUint64(ptr,true).toString(16).padStart(16,"0")
  if(status || value!==expected[i]) throw Error(name+" status "+status+" value "+value+" expected "+expected[i])
  console.log(name,value)
}
