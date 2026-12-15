const assert = require('node:assert/strict')
const fs = require('node:fs')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("walk.wasm"))).exports
const heap = api.memory.grow(4)*65536
const mb = api.memory.buffer
const answer = heap+256
let next=0, ptr=0
function reset() { next=heap+512; ptr=heap }
function slice(items, width=4) {
    const start=next
    next+=Math.ceil(items.length*width/8)*8
    const desc=ptr
    ptr+=8
    new Uint32Array(mb,desc,2).set([start,items.length])
    if(width===8)new BigUint64Array(mb,start,items.length).set(items.map(BigInt))
    else new Uint32Array(mb,start,items.length).set(items)
    return desc
}
function buffer(desc) {const [p,n]=new Uint32Array(mb,desc,2);return new Uint32Array(mb,p,n)}
function run(fn,...args){
    assert.equal(api['laser_cs_'+fn](...args,answer),0)
    return new Uint32Array(mb,answer,1)[0]
}
function vectors(file) {
    return fs.readFileSync(file,"utf8").trim().split("\n").map(line=>line.trim().split(" ").map(Number))
}
function take(a){const n=a.shift();return a.splice(0,n)}
let queries=0,visits=0
for(const a of vectors("vectors.txt")){
    reset()
    const rows=slice(take(a)),cells=slice(take(a),8),ranges=slice(take(a)),edges=slice(take(a)),text=take(a)
    const stack=slice(Array(256).fill(0)),dst=slice(Array(512).fill(0))
    const r=buffer(ranges),e=buffer(edges)
    function items(id){return id===4294967295?[]:Array.from(e.slice(r[2*id],r[2*id+1]))}
    while(a.length){
        const [mode,id,rev]=a.splice(0,3)
        const expected=take(a)
        const n=run('walk_collect',mode,id,rev,rows,cells,ranges,edges,stack,dst)
        assert(n<=512)
        const got=[]
        for(let i=0;i<n;i+=mode>=5?1:6){
            const [v,single,names,index]=buffer(dst).subarray(i,i+4)
            if(mode<=1)got.push(items(v).length,...items(v))
            else got.push(v)
            if(mode<=1||mode===4){
                const bound=[single,...items(names),index].filter(x=>x!==4294967295)
                got.push(Number(bound.length===0),0,bound.length)
                for(const b of bound){
                    const bytes=text.slice(r[2*b],r[2*b+1])
                    got.push(bytes.length,...bytes)
                }
            }
        }
        assert.deepEqual(got,expected)
        queries++
    }
}
for(const a of vectors('locations.txt')){
    reset()
    const rows=slice(take(a)),cells=slice(take(a),8),ranges=slice(take(a)),edges=slice(take(a))
    const root=a.shift(),step=take(a),expected=take(a)
    const stack=slice(Array(256).fill(0)),ids=slice(Array(128).fill(0)),maps=slice(Array(32).fill(0))
    function request(id){
        run('span_request',id,rows,cells)
        return Array.from(new Uint32Array(mb,answer,5))
    }
    if(step.length)assert.deepEqual(request(run('step_span',root,rows,cells)),step)
    const n=run('visit_spans',root,rows,cells,ranges,edges,stack,ids,maps)
    assert.equal(5*n,expected.length)
    const order=Array.from(buffer(ids).slice(0,n))
    assert.deepEqual(order.flatMap(request),expected)
    const replies=expected.map((_,i)=>10+i)
    new Uint32Array(mb,answer,1)[0]=0
    assert.equal(run('spans_commit',rows,slice(order),slice(replies),maps,cells,ranges,edges,slice(Array(64).fill(0))),1)
    assert.deepEqual(order.flatMap(request),replies)
    visits+=n
}
console.log('wasm queries',queries,'locations',visits)
