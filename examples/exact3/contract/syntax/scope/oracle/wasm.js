const fs = require("node:fs")
const assert = require("node:assert/strict")
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("scope.wasm"))).exports
const heap = k.memory.grow(8)*65536
let next,header,total=0,links=0
function reset(){next=heap+512;header=heap+8}
function slice(items,width=4,pad=0) {
  const pos=header
  header+=8
  const n=items.length+pad
  new Uint32Array(k.memory.buffer,pos,2).set([next,n])
  const data=width===1?new Uint8Array(k.memory.buffer,next,n):
    width===4?new Uint32Array(k.memory.buffer,next,n):new BigUint64Array(k.memory.buffer,next,n)
  data.fill(width===8?0n:0)
  data.set(width===8?items.map(BigInt):items)
  next+=Math.ceil(n*width/8)*8
  return pos
}
function get(p,w=4){
  const [offset,len]=new Uint32Array(k.memory.buffer,p,2)
  const Type=w===1?Uint8Array:w===8?BigUint64Array:Uint32Array
  return new Type(k.memory.buffer,offset,len)
}
function run(fn,...args){
  assert.equal(k['laser_cs_'+fn](...args,heap),0,fn)
  total++
  return new Uint32Array(k.memory.buffer,heap,1)[0]
}
function take(a){return a.splice(0,a.shift())}
for(const line of fs.readFileSync("roles.txt","utf8").trimEnd().split("\n")){
  reset()
  const [hex,...parts]=line.trim().split(" ")
  const src=slice(Buffer.from(hex,'hex'),1),dst=slice([],4,parts.length)
  assert.equal(run("scope_literal_roles",src,dst)*3,parts.length)
  assert.deepEqual([...get(dst)],parts.map(Number))
}
for (const line of fs.readFileSync("vectors.txt","utf8").trim().split("\n")){
  reset()
  const a=line.split(" ").map(Number)
  const [mode,id]=a.splice(0,2)
  const rows=slice(take(a)),cells=slice(take(a),8)
  const r=take(a),ranges=slice(r,4,512),edges=slice(take(a))
  const b=take(a),buf=slice(b,1,1024),table=slice(take(a)),answer=take(a)
  const meta=slice([r.length/2,b.length,0,0]),log=slice([],4,512)
  const tree=[rows,cells,ranges,edges,buf]
  function word(i){return [...get(buf,1).slice(get(ranges)[2*i],get(ranges)[2*i+1])]}
  if(mode===4){
    const eligible=run("implicit_notfound",id,...tree)
    assert.equal(eligible,answer.shift())
    if(eligible){
      const field=(row,index)=>Number(get(cells,8)[get(rows)[4*row+2]+index])
      const component=get(edges)[get(ranges)[2*field(id,26)]]
      const count=run("implicit_notfound_view",field(id,1),field(component,16),...tree,meta,log)
      assert.equal(count,1)
      assert.deepEqual(word(get(log)[2]),take(answer))
      links++
    }
    assert.equal(answer.length,0)
    continue
  }
  if(mode<2){
    let n=run(mode?"scope_collect":"summary",id,...tree,log)
    const actual=[],expected=[]
    for(let i=0;i<n;i++)actual.push([get(log)[4*i],...word(get(log)[4*i+1])])
    while(answer.length)expected.push([answer.shift(),...take(answer)])
    assert.deepEqual(actual.sort(),expected.sort())
    continue
  }
  const status=mode===2?run("rescope",id,table,0,slice([],1),...tree,meta,log):
    run("resolve_clock_timelines",id,1,table,...tree,meta,log)
  assert.equal(status,answer.shift())
  if(status){
    assert.deepEqual(word(get(log)[1]),take(answer))
    const offset=get(rows)[4*get(log)[2]+2]
    assert.deepEqual([...get(cells,8).slice(offset,offset+4)].map(Number),answer.splice(0,4))
  }
  while(answer.length){
    const row=answer.shift()
    assert.equal(get(rows)[4*row+1],answer.shift())
    assert.deepEqual(word(Number(get(cells,8)[get(rows)[4*row+2]])),take(answer))
  }
}
console.log("wasm",total-links,"links",links)
