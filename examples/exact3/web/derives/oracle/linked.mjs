// Independent ABI checks on the shared seams. The caller owns all rows.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base=k.memory.grow(1)*65536
const u=(...a)=>Uint32Array.from(a)
const w=(...a)=>BigUint64Array.from(a,BigInt)
const b=(...a)=>Buffer.from(a)
let count=0
function run(fn,args){
    let at=base+256
    const mem=()=>Buffer.from(k.memory.buffer)
    const copies=[]
    const params=args.map((v,i)=>{
        if(typeof v==='number')return v
        const p=base+8*i
        at=(at+7)&~7
        mem().writeUInt32LE(at,p)
        mem().writeUInt32LE(v.length,p+4)
        const buf=Buffer.from(v.buffer,v.byteOffset,v.byteLength)
        buf.copy(mem(),at)
        copies.push([buf,at])
        at+=buf.length
        mem()[at++]=0xa5
        return p
    })
    const result=base+224
    mem().fill(0x55,result,result+8)
    assert.equal(k['laser_web_derives_'+fn](...params,result),0)
    for(const [v,p] of copies){
        assert.equal(mem()[p+v.length],0xa5)
        mem().copy(v,0,p,p+v.length)
    }
    count++
    return Number(mem().readBigInt64LE(result))
}
function resources(){
    const args=w(11,22,33,44)
    const pages=w(8,88,89,9,90,91)
    const rows=u(7,1,1,0,0,0,0,8,2,2,0,1,0,0,9,0,0,0,0,0,0)
    const perform=(rows,pages,one,total,n,expected)=>{
        const spans=new BigUint64Array(total).fill(99n)
        const ends=new Uint32Array(n).fill(0xaaaaaaaa)
        const r=run('resources',[rows,args,pages,new BigUint64Array(one),spans,ends])
        assert.equal(r,expected)
        return [Array.from(spans,Number),Array.from(ends)]
    }
    assert.deepEqual(perform(rows,pages,5,8,3,8),[[22,33,44,11,88,89,90,91],[1,6,8]])
    assert.deepEqual(perform(new Uint32Array(42),w(),0,0,6,0),[[],[0,0,0,0,0,0]])
    assert.deepEqual(perform(u(),w(),0,0,0,0),[[],[]])
    assert.deepEqual(perform(u(7,0,0,0,0,0,0),w(),0,0,1,0),[[],[0]])
    for(const [n,m,c] of [[4,8,3],[5,7,3],[5,8,2],[0,8,3],[5,0,3]])perform(rows,pages,n,m,c,-1)
    for(const length of [1,2,3,4,5,6,8])perform(new Uint32Array(length),pages,8,8,3,-3)
    for(const length of [1,2,4])perform(u(),new BigUint64Array(length),0,0,0,-3)
    perform(u(7,4,1,0,0,0,0),w(),8,8,3,-3)
}
const tests={resources}
for(const [name,test] of Object.entries(tests))if(!process.argv[3]||name===process.argv[3])test()
assert(count>0)
console.log(count)
