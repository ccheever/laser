// Independent ABI checks on the shared seams. The caller owns all rows.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base=k.memory.grow(1)*65536
const u=(...a)=>Uint32Array.from(a)
const w=(...a)=>BigUint64Array.from(a,BigInt)
const b=(...a)=>Buffer.from(a)
let count=0, bypass, wrong
const observed=new Set()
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
    observed.add(fn)
    if(fn!==bypass)assert.equal(k['laser_web_derives_'+fn](...params,result),0)
    if(fn===wrong)mem().writeBigInt64LE(12345678n,result)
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
function visits(){
    const nodes=u(0,0,0,0,0,3,0,0)
    const props=u(1,8,0,6,0,0,8,1,6,0,0,8,0,0,0)
    assert.equal(run('property',[nodes,props,b(0,2,7,0,0,0,40),0,8]),4294967303)
    assert.equal(run('property',[nodes,props,b(),0,8]),8589934591)
    assert.equal(run('property',[nodes,props,b(),0,9]),-1)
    assert.equal(run('property',[nodes,props,b(),1,8]),-1)
    const handlers=u(9,0,2,5,8,3,4,6)
    for(const [id,n,expected] of [[0,3,3],[1,3,3],[2,3,-3],[1,2,-1]]){
        const out=new Uint32Array(n)
        assert.equal(run('handler',[handlers,id,out]),expected)
        if(expected===3)assert.deepEqual([...out],id?[3,4,6]:[0,2,5])
    }
    const actions=u(7,2,4,3,1,5,6,0,7,9,9,9,1,8,9)
    const four=new Uint32Array(8)
    assert.equal(run('frames',[new Uint32Array(20),0,four]),5)
    assert.deepEqual([...four],[1,1,2,2,3,3,4,4])
    const frames=new Uint32Array(6)
    assert.equal(run('frames',[actions,2,frames]),11)
    assert.deepEqual([...frames],[3,7,8,8,9,10])
    assert.equal(run('frames',[actions,0,new Uint32Array(5)]),-1)
    assert.equal(run('frames',[u(1),0,u()]),-3)
    assert.equal(run('frames',[u(),0,u()]),1)
    assert.equal(run('frames',[u(0,0,0,0,0),4294967293,u(0,0)]),4294967295)
    assert.equal(run('frames',[u(0,0,0,0,0),4294967294,u(0,0)]),-3)
    for(const [i,message] of ['field can be sensitive','visit writes need a structured expression stack','a windowed scroll record needs its keyed list'].entries()){
        const out=Buffer.alloc(message.length)
        assert.equal(run('failure',[i,out]),message.length)
        assert.equal(out.toString(),message)
        assert.equal(run('failure',[i,out.subarray(1)]),-1)
    }
    assert.equal(run('failure',[3,Buffer.alloc(64)]),-3)
}
function children(){
    const none=0xffffffff
    const node=(p,a,start=0,len=0)=>[0,p,a,0,start,len,0,0]
    const region=(p,a,start=0,n=0)=>[0,p,a,0,0,0,0,0,start,n]
    const rows=u(...node(none,none),...node(0,none,0,1),...node(1,none),...node(0,1))
    const roots=u(...region(1,none),...region(2,none))
    const props=u(0,12,0,0,0)
    const args=[rows,props,roots,u(),u(none,none),b(1,0),b(8,24,0,8),12]
    function test(args,n,want){
        const out=new Uint32Array(n).fill(0xdeadbeef)
        const code=run('children',[...args,out])
        if(Array.isArray(want)){
            assert.equal(code,want.length/3)
            assert.deepEqual([...out],want)
        }else assert.equal(code,want)
    }
    test(args,12,[0,0,10,1,0,27,2,0,4,1,2,8])
    test(args,11,-1)
    test([u(),u(),u(),u(),u(),b(),b(),12],0,[])
    test([u(...node(1,none)),u(),u(),u(),u(),b(),b(0),12],3,-3)
    for(const [at,value] of [[4,u(none)],[5,b(0)],[6,b(8,0,0)]]){
        const bad=args.slice()
        bad[at]=value
        test(bad,13,-3)
    }
    for(const [arm,ordinal,mask] of [[0,0,6],[1,0,0],[0,1,0],[1,1,6],[1,none,6]]){
        test([u(...node(none,arm),...node(0,arm)),u(),u(...region(none,none,0,2),...region(0,arm)),u(0,0),u(ordinal,none),b(0,0),b(0,0),12],6,[0,arm+1,mask,1,arm+1,0])
    }
    test([u(...node(none,none),...node(0,0)),u(),u(...region(0,none)),u(0),u(none),b(0),b(0,0),12],6,[0,0,4,1,1,0])
}
const tests={resources,visits,children}
for(const [name,test] of Object.entries(tests))if(!process.argv[3]||name===process.argv[3])test()
assert(count>0)
const normal=count
if(!process.argv[3]){
    for(const name of observed){
        bypass=name
        assert.throws(()=>Object.values(tests).forEach(test=>test()),{code:'ERR_ASSERTION'},'omitted '+name)
        bypass=undefined
        wrong=name
        assert.throws(()=>Object.values(tests).forEach(test=>test()),{code:'ERR_ASSERTION'},'replaced '+name)
        wrong=undefined
    }
    console.log(JSON.stringify({normal,omitted:[...observed],replaced:[...observed]}))
}else console.log(normal)
