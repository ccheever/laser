import {readFileSync} from "node:fs"
const [wasm, values, scenes] = process.argv.slice(2)
const {instance} = await WebAssembly.instantiate(readFileSync(wasm))
const {memory,__heap_base,laser_la_views_replay,laser_la_views_projection_test,laser_la_views_protocol} = instance.exports
const base=__heap_base.value
memory.grow(16)
const words=new Uint32Array(memory.buffer,base)
const src=new Uint8Array(memory.buffer,base+32)
function check(name,code) {
    if(code!==0 || words[4]!==0){
        console.error("mismatch",name,"trap",code,"offset",words[4])
        process.exit(7)
    }
}
check("protocol",laser_la_views_protocol(base+16))
const scalar=readFileSync(values)
src.set(scalar)
words.set([base+32,scalar.length,0,0,0xffffffff])
check("values",laser_la_views_replay(base,base+16))
const cases=readFileSync(scenes)
let n=0
for(let i=0;i<cases.length;){
    const len=cases.readUInt32LE(i)
    const cap=cases.readUInt32LE(i+4)
    i+=8
    src.set(cases.subarray(i,i+len))
    words.set([base+32,len,base+32+len,cap,0xffffffff])
    check("projection "+n,laser_la_views_projection_test(base,base+8,base+16))
    i+=len
    n++
}
console.log("Wasm matched the protocol, value trace and",n,"projections")
