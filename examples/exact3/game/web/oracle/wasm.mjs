import {readFileSync} from "node:fs"
const {instance} = await WebAssembly.instantiate(readFileSync("suite.wasm"))
const {memory} = instance.exports
const ptr = memory.grow(1)*65536
const output = new Uint8Array(memory.buffer,ptr,1)
let n=0
for(const [name,fn] of Object.entries(instance.exports)){
    if(!name.startsWith("laser_test_")) continue
    output[0]=0
    const code=fn(ptr)
    if(code!==0 || output[0]!==1) throw Error(name+" status "+code)
    n++
}
if(!n || n!==Number(process.argv[2])) throw Error("missing exports")
console.log(n+" wasm32 tests passed")
