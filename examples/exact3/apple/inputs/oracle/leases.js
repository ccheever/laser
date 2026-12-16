const assert=require('node:assert/strict')
const k=new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync(process.argv[2]))).exports
const p=k.memory.grow(1)*65536,v=new DataView(k.memory.buffer),out=p+64
function length(i,n){v.setUint32(p+8*i+4,n,true)}
function loan(i,n) {
  const a=p+128+1024*i
  v.setUint32(p+i*8,a,true);length(i,n)
  return a
}
const state=loan(0,2),live=loan(1,60),notices=loan(2,60),stamps=loan(3,20),dst=loan(4,1),src=loan(5,1)
const records=new Map(),queue=[]
let calls=0
function check(){
  assert.equal(v.getUint32(state,true),records.size)
  assert.equal(v.getUint32(state+4,true),queue.length)
  let i=0
  for(const [id,[seed,stream]] of records){
    const ptr=live+24*i
    assert.equal(v.getBigUint64(ptr,true),id)
    assert.equal(v.getBigUint64(ptr+8,true),BigInt(i))
    assert.equal(v.getBigUint64(ptr+16,true),BigInt(stream))
    checkStamp(stamps+i*40,seed)
    i++
  }
  calls++
}
function checkStamp(a,seed){
  for(let j=0;j<10;j++)assert.equal(v.getUint32(a+4*j,true),seed+j)
}
function push(id,start=true,stream=false,short=false){
  const before=new Uint8Array(k.memory.buffer,stamps,800).slice()
  const seed=calls*11+1
  for(let j=0;j<10;j++)v.setUint32(src+j*4,seed+j,true)
  assert.equal(k.laser_ai_start_module(p,p+8,p+16,p+24,id,src,+start,+stream,out),0)
  let index=-1
  if(!short){
    index=queue.length
    if(start)records.set(id,[seed,stream])
    else {
      records.delete(id)
      const at=queue.findIndex(([key,add])=>add && key===id)
      if(at>=0)index=at
    }
    if(index<queue.length)queue.splice(index,1)
    else queue.push([id,start])
  }
  assert.equal(v.getBigInt64(out,true),BigInt(index))
  if(short)assert.deepEqual(new Uint8Array(k.memory.buffer,stamps,800),before)
  check()
}
function answer(id,finish,body,short=false){
  const ok=!short&&records.has(id)&&(finish||body)
  assert.equal(k.laser_ai_reply_module(p,p+8,p+24,id,+finish,+body,p+32,out),0)
  assert.equal(v.getUint8(out),+ok)
  if(ok){
    checkStamp(dst,records.get(id)[0])
    if(finish)records.delete(id)
  }
  check()
}
for (const [i,n] of [[0,1],[3,0],[1,0],[2,0]]){
  length(i,n);push(0n,true,false,true);length(i,[2,60,60,20][i])
}
length(1,3);length(3,1);push(3n)
length(1,60);length(3,20);push(4n,true,true);push(5n);push(3n,true,true)
push(4n,false);push(9n,false)
for(const [i,n] of [[0,1],[3,1],[4,0]]){
  length(i,n);answer(3n,true,true,true);length(i,[2,60,60,20,1][i])
}
length(3,2);push(6n,true,false,true)
answer(5n,false,true);answer(3n,false,false);answer(8n,true,true)
answer(3n,true,false);push(7n);answer(7n,true,true);answer(5n,true,false)
console.log(calls,'module transitions')
