import fs from 'node:fs'
import assert from 'node:assert/strict'

export async function contextCalls() {
    const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
    const [plans,cases]=JSON.parse(fs.readFileSync('context.json'))
    const base=k.memory.grow(8)*65536
    const memory=()=>Buffer.from(k.memory.buffer)
    const dest=base+256
    let calls=0
    const addr=i=>base+512+16384*i
    function slot(i,n,bytes) {
        const a=base+i*8
        if (bytes) {
            assert.ok(bytes.length<=16384)
            Buffer.from(bytes).copy(memory(),addr(i))
        }
        memory().writeUInt32LE(addr(i),a)
        memory().writeUInt32LE(n,a+4)
        return a
    }
    const put=(i,b,width=1)=>slot(i,b.length/width,b)
    const check=rc=>{assert.equal(rc,0);calls++}
    const scalar=(rc,n)=>{check(rc);assert.equal(Number(memory().readBigInt64LE(dest)),n)}
    const bytes=(i,b)=>assert.deepEqual(memory().subarray(addr(i),addr(i)+b.length),Buffer.from(b))
    for (const [op,row] of cases) {
        if (op==='locale') {
            const [root,name,want]=row
            for (const n of [want.length-1,want.length]) {
                scalar(k.laser_xcli_admit_locale(put(0,root),put(1,name),slot(2,n),dest),n<want.length?-1:n)
                if(n===want.length)bytes(2,want)
            }
        } else if (op==='next') {
            const [keys,sites]=row
            for(const [i,at,next,count,index] of [[0,0,21,2n,2],[1,21,50,3n,0],[2,50,73,2n**64n-1n,3],[3,73,0,0n,0]]){
                check(k.laser_xcli_admit_next(put(0,keys),put(1,sites),at,BigInt(17+i),slot(2,4),dest))
                assert.equal(memory()[dest],Number(i!==3))
                if(i!==3)assert.deepEqual([0,1,2,3].map(j=>memory().readBigUInt64LE(addr(2)+j*8)),[BigInt(next),count,BigInt(index),BigInt(18+i)])
            }
        } else {
            const [caseId,key,host,ids,expect,points,answer]=row
            const [p,strings,pool,extra,names,paths,text,files]=plans[caseId]
            for(const n of new Set([1,expect.length/8])){
                check(k.laser_xcli_admit_requests(put(0,key),put(1,host),1,0,put(2,ids,4),put(3,p,4),
                    put(4,strings),put(5,pool),put(6,extra,4),put(7,names),slot(8,128),slot(9,129),slot(10,n),dest))
                assert.equal(memory().readUInt32LE(dest),expect.length/8)
                if(n===expect.length/8)bytes(10,expect)
            }
            for(const n of new Set([Math.max(0,answer.length-1),answer.length])){
                scalar(k.laser_xcli_admit_ranges(expect[0],put(0,paths),put(1,text),put(2,files,4),put(3,points,4),
                    slot(4,points.length/16),slot(5,n),dest),n<answer.length?-1:n)
                if(n===answer.length)bytes(5,answer)
            }
        }
    }
    const framed=s=>[s.length,0,0,0,...Buffer.from(s)]
    const rows=[...framed('other'),...framed('x'),...framed('value.style.color'),...framed('range')]
    for(const [n,expected] of [[0,0],[1,1],[2,0]]){
        check(k.laser_xcli_admit_previous(put(0,Buffer.from('host.ios.node.2.style.color')),put(1,Buffer.from('range')),put(2,rows),n,dest))
        assert.equal(memory()[dest],expected)
    }
    check(k.laser_xcli_style_edges(dest))
    assert.equal(memory()[dest],1)
    check(k.laser_xcli_context_edges(dest))
    assert.equal(memory()[dest],1)
    return calls
}
