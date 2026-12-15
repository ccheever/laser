// Resolve regions in the expression owner's ABI and pass the results on
// to bindings. Compare both guards with their original Rust answers.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base=k.memory.grow(1)*65536
const mem=Buffer.from(k.memory.buffer)
function span(offset, input) {
    const p=base+offset
    mem.writeUInt32LE(p+8,p)
    mem.writeUInt32LE(input.length,p+4)
    Buffer.from(input.buffer).copy(mem,p+8)
    return p
}
const result=base+512
const rows=span(0,new Uint32Array([0,0,0,41, 1,0,0,1, 2,3,0,2, 4,0,0,99]))
function region(shift,depth) {
    assert.equal(k.laser_web_expr_frames(rows,1,3,shift,3,depth,result),0)
    return Number(mem.readBigInt64LE(result))
}
assert.equal(region(0,0),99)
assert.equal(region(1,2),0)
assert.equal(region(4,0),-3)
const frames=new Uint32Array([region(1,0),region(1,1)])
assert.deepEqual([...frames],[2,1])
const regions=span(128,frames)
let pairs=0
for(const [op,visit,code,names,guard,name] of JSON.parse(readFileSync('oracle/queries.json'))){
    if(op!==7)continue
    const input=span(192,new Uint8Array(code))
    const ids=span(320,new Uint32Array(names))
    assert.equal(k.laser_web_bindings_name_guard(input,regions,visit,result),0)
    assert.equal(Number(mem.readBigInt64LE(result)),guard)
    assert.equal(k.laser_web_bindings_visit_name(input,regions,ids,visit,result),0)
    assert.equal(Number(mem.readBigUInt64LE(result)),name)
    pairs++
}
assert.ok(pairs>0)
console.log(JSON.stringify({pairs,regions:[...frames]}))
