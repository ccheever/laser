import {readFileSync} from "node:fs"
const file=readFileSync(process.argv[2]||process.env.S+"/suite.wasm")
const prefix=process.argv[3]||"laser_test_gd_"
const {instance:{exports:e}}=await WebAssembly.instantiate(file)
const ptr=e.memory.buffer.byteLength
e.memory.grow(1)
const result=new Uint8Array(e.memory.buffer,ptr)
const tests=Object.keys(e).filter(k=>k.startsWith(prefix))
if (!tests.length) throw Error("no tests")
for(const name of tests){
  result[0]=0
  const status=e[name](ptr)
  if(status || result[0]!==1) throw Error(name+" status "+status+" value "+result[0])
}
console.log("wasm32",tests.length,"passed")
