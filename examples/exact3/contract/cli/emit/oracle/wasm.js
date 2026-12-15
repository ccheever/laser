const fs = require("node:fs")
const assert = require("node:assert/strict")
const moduleBytes = fs.readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const base = w.memory.grow(8) * 65536
let pos
function loan(bytes, width=1) {
    const d = pos
    const data = new DataView(w.memory.buffer)
    data.setUint32(d,d+8,true)
    data.setUint32(d+4,bytes.length/width,true)
    new Uint8Array(w.memory.buffer,d+8,bytes.length).set(bytes)
    pos=(d+8+bytes.length+7)&~7
    return d
}
const lines=fs.readFileSync(process.argv[3],"utf8").trimEnd().split("\n")
for(const line of lines){
    const [label,mode,p,ok,text]=JSON.parse(line)
    const want=Buffer.concat([Buffer.from([1-ok]), Buffer.from(text)])
    const name=({16:"module_rust",17:"typescript",18:"rust",19:"rust_json",20:"typescript_exporting",21:"emit_invalid"})[mode] || "rust_with_options"
    for(const delta of [0,1]){
        pos=base+8
        const args=[loan(p)]
        if(mode<16)args.push(mode)
        if(mode===17||mode===20)args.push(loan(Buffer.alloc(4*p.length),4))
        const d=loan(Buffer.alloc(want.length-delta,0xcc))
        assert.equal(w["laser_cli_"+name](...args,d,base),0,label)
        const n=Number(new DataView(w.memory.buffer).getBigInt64(base,true))
        assert.equal(n,delta?-1:want.length,label)
        if(!delta)assert.deepEqual(Buffer.from(w.memory.buffer,d+8,n),want,label)
    }
}
console.log("Wasm vectors",lines.length)
