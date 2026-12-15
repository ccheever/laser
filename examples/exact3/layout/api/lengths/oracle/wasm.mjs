import {readFileSync} from "node:fs"
const [wasm, wire] = process.argv.slice(2)
const {instance} = await WebAssembly.instantiate(readFileSync(wasm))
const {memory, laser_la_lengths_probe: probe, __heap_base} = instance.exports
memory.grow(1)
const base = __heap_base.value
const buf = new Uint32Array(memory.buffer, base, 16000)
const bytes = readFileSync(wire)
const data = new Uint32Array(bytes.buffer,bytes.byteOffset,bytes.length/4)
let bad=0, count=0
for(let off=0;off<data.length;count++){
    const n=data[off++], m=data[off++]
    const src=data.subarray(off,off+n)
    off+=n
    const dst=data.subarray(off,off+m)
    off+=m
    buf.set([base+32,n,base+32+n*4,640,0])
    buf.set(src,8)
    buf.fill(0xdeadbeef,8+n,8+n+640)
    const code=probe(base,base+8,base+16)
    const got=buf.slice(8+n,8+n+buf[4])
    if(code || got.length!==m || dst.some((x,i)=>got[i]!==x)){
        if(bad++<6) console.log("mismatch",count,code,[...src].slice(0,20),[...dst].flatMap((x,i)=>got[i]===x?[]:[[i,x,got[i]]]).slice(0,5))
        // A mutated loop may become unbounded on the next extreme exponent.
        if (process.argv[4] === 'private') process.exit(1)
    }
}
console.log({count,bad})
if(bad)process.exit(1)
if (process.argv[4] === 'private') {
    buf[4] = 0xdeadbeef
    const code = instance.exports.laser_la_lengths_privates(base+16)
    if (code || buf[4]) throw Error('private test failed '+buf[4])
}
