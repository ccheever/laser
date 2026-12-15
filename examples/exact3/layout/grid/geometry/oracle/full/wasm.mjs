import {readFileSync} from "node:fs"
const [wasm, wire, mutation] = process.argv.slice(2)
const instance = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(wasm)))
const {memory, laser_gd_geometry_call: probe, __heap_base} = instance.exports
memory.grow(1)
const base = __heap_base.value
const buf = new Uint32Array(memory.buffer, base, 16000)
buf[0]=0xdeadbeef
if (instance.exports.laser_gd_geo_guards(base)) throw Error("geometry guard trapped")
const guard=buf[0]
const bytes = readFileSync(wire)
const data = new Uint32Array(bytes.buffer,bytes.byteOffset,bytes.length/4)
let bad=0, count=0
for(let off=0;off<data.length;count++){
    const n=data[off++], m=data[off++]
    const src=data.subarray(off,off+n)
    off+=n
    const dst=data.subarray(off,off+m)
    off+=m
    if (mutation && src[0]!==Number(mutation)) continue
    buf.set([base+32,n,base+32+n*4,48,0])
    buf.set(src,8)
    buf.fill(0xdeadbeef,8+n,8+n+48)
    const code=probe(base,base+8,base+16)
    const got=buf.slice(8+n,8+n+buf[4])
    if(code || got.length!==m || dst.some((x,i)=>got[i]!==x)){
        if(bad++<6) console.log("mismatch",count,code,[...src].slice(0,20),[...dst].flatMap((x,i)=>got[i]===x?[]:[[i,x,got[i]]]).slice(0,5))
        if (mutation) break
    }
}
if (guard) {
    if (!mutation) throw Error("geometry guard "+guard)
    console.log("guard refused mutant",guard)
}
console.log({count,bad})
if(bad && !mutation)process.exit(1)
