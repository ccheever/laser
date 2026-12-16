import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'

const {instance: {exports: k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base = Number(k.__heap_base.value)
function check(path, value, want, code) {
    const a = Uint32Array.from(path)
    const args = [Buffer.from(a.buffer), value, want]
    const end = base+65+args.reduce((n,b)=>n+b.length,0)
    if (end > k.memory.buffer.byteLength)
        k.memory.grow(Math.ceil((end-k.memory.buffer.byteLength)/65536))
    let mem = Buffer.from(k.memory.buffer)
    let cursor = base+64
    for (let i=0; i<args.length; i++) {
        mem.writeUInt32LE(cursor,base+i*8)
        mem.writeUInt32LE(i===0 ? a.length : args[i].length,base+i*8+4)
        if (i<2) {
            args[i].copy(mem,cursor)
            cursor+=args[i].length
        }
    }
    mem.fill(165,cursor,end)
    assert.equal(k.laser_web_shapes_project(base,base+8,base+16,base+24),0)
    mem=Buffer.from(k.memory.buffer)
    assert.equal(Number(mem.readBigInt64LE(base+24)),code??want.length)
    if (code===undefined) assert.deepEqual(mem.subarray(cursor,end-1),want)
    else assert.deepEqual(mem.subarray(cursor,end-1),Buffer.alloc(want.length,165))
    assert.equal(mem[end-1],165)
}
let cases=0
for (const line of readFileSync('cases.tsv','utf8').trimEnd().split('\n')) {
    const [a,v,w,len]=line.split('\t')
    const paths=a.split(',').map(Number)
    const bytes=Buffer.from(v,'hex')
    const want=Buffer.from(w,'hex')
    assert.equal(want.length,Number(len))
    check(paths,bytes,want)
    if(want.length) check(paths,bytes,want.subarray(1),-1)
    cases++
}
for(const path of [[],[2],[0,2],[1,2],[3,2,1],[2,3]])
    check(path,Buffer.from([3]),Buffer.alloc(0),-3)
for(const raw of ['', '000000', '03ff', '06ffffffff','02ffffffff','ff','0201000000ff'])
    check([2,2],Buffer.from(raw,'hex'),Buffer.alloc(0),-2)
console.log(cases)
