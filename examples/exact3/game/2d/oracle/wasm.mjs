import {readFileSync} from "node:fs"
const {instance:{exports:e}}=await WebAssembly.instantiate(readFileSync("tests.wasm"))
const ptr=e.memory.buffer.byteLength
e.memory.grow(1)
const result=new Uint8Array(e.memory.buffer,ptr)
const tests=Object.keys(e).filter(k=>k.startsWith("laser_test_g2_"))
for(const name of tests){
  result[0]=0
  if(e[name](ptr) || result[0]!==1) throw Error(name)
}
console.log(tests.length)
