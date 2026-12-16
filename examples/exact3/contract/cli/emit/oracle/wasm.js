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
// Distinct IDs make a swapped field visible at the Wasm boundary too.
pos=base+8
function ids(values) { return loan(new Uint8Array(new Uint32Array(values).buffer),4) }
const entries=ids([3,4,5])
const result=()=>Number(new DataView(w.memory.buffer).getBigInt64(base,true))
assert.equal(w.laser_cli_emit_overlay(27,3,4,entries,base),0)
assert.equal(result(),5)
const req=loan(Buffer.alloc(72),8)
assert.equal(w.laser_cli_emit_driver(1,3,4,entries,loan([],8),req,base),0)
assert.equal(new DataView(w.memory.buffer).getUint32(base,true),2)
assert.deepEqual([...new BigUint64Array(w.memory.buffer,req+8,9)],[1n,1n,0n,21n,5n,0n,3n,10n,4294967295n])
const dst=ids(Array(10).fill(0))
assert.equal(w.laser_cli_emit_batch(ids([13,12,11,10,9,8]),dst,base),0)
assert.equal(result(),1)
assert.deepEqual([...new Uint32Array(w.memory.buffer,dst+8,6)],[13,12,11,10,9,8])
assert.equal(w.laser_cli_emit_lease(ids([1,2,3,4,5]),ids([6,7,8,9]),ids([10]),dst,base),0)
assert.equal(result(),10)
assert.deepEqual([...new Uint32Array(w.memory.buffer,dst+8,10)],[1,2,3,4,5,6,7,8,9,10])
// A checked tagged enum has a nonempty wire label but prints "".
// Its alias is a different string ID from the original name.
const table=Buffer.alloc(131)
table[0]=104
table[4]=3
for (let i=1;i<=12;i++) table[8*i]=128
for (let i=0;i<3;i++) { table[104+8*i]=i;table[108+8*i]=1 }
table.write("XAB",128)
const dict=loan(table), notes=ids([0,0,0]), out=loan(Buffer.alloc(80))
function render(words,body){
    assert.equal(w.laser_cli_emit_editor(dict,ids(words),body,notes,out,base),0)
    const n=result()
    return n<0?n:Buffer.from(w.memory.buffer,out+8,n).toString()
}
const tagged=[0,10,0,1,1,2]
assert.equal(render([],1),-5)
assert.equal(render(tagged,1),-6)
assert.equal(render(tagged,0),"A")
assert.deepEqual([...new Uint32Array(w.memory.buffer,notes+8,3)],[1,0,1])
assert.equal(render([...tagged,1,7,0,0,0],1),'{ "": number }')
assert.equal(render([...tagged,1,12,0,0,0],1),-4)
assert.equal(render([...tagged,...tagged],1),-2)
