const assert=require('node:assert/strict')
const k=new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync(process.argv[2]))).exports
const p=k.memory.grow(1)*65536,v=new DataView(k.memory.buffer),out=p+96
let calls=0
function loan(i,x,n=x.length) {
  const ptr=p+128+512*i
  v.setUint32(p+8*i,ptr,true)
  v.setUint32(p+8*i+4,n,true)
  if(i===2||i===4)return new Uint8Array(k.memory.buffer,ptr,64).fill(0).set(x)
  const a=i===5||i===7?new Uint32Array(k.memory.buffer,ptr,64):new BigUint64Array(k.memory.buffer,ptr,64)
  a.fill(i===5||i===7?0:0n);a.set(x);return a
}
function test(w,r,s,c,room=2+w.length+r.length,cap=1+c.length,count=1,scratch=w.length+r.length+c.length) {
  loan(0,w);loan(1,r);loan(2,s)
  loan(3,c);loan(4,[],scratch)
  const slots=loan(5,[],room),ab=loan(6,[88n],cap)
  assert.equal(k.laser_ai_route(p,p+8,p+16,p+24,p+32,p+40,p+48,count,out),0)
  calls++
  const got=Number(v.getBigInt64(out,true))
  if(room<2+w.length+r.length||cap<count+c.length||r.length!==s.length||scratch<w.length+r.length+c.length) {
    assert.equal(got,-1);assert.equal(ab[0],88n);return
  }
  const pending=new Set(c)
  const select=(arr,skip=[])=>arr.map((_,i)=>i).filter(i=>skip[i]||!pending.delete(arr[i]))
  const a=select(w),b=select(r,s),abort=[...Array(count).fill(88n),...c.filter(x=>pending.delete(x))]
  assert.deepEqual([...slots.slice(0,2+a.length+b.length)],[a.length,b.length,...a,...b])
  assert.equal(got,abort.length)
  assert.deepEqual([...ab.slice(0,got)],abort)
}
test([],[],[],[])
test([2n],[2n],[0],[2n,2n,8n,0n])
for(const n of [0,1,2,3,4,5,6])test([1n],[2n],[0],[2n,3n],n)
test([],[1n],[],[])
test([],[],[],[],2,0)
test([],[],[ ],[8n],2,1)
test([],[],[],[],2,0,0)
test([],[],[],[9n],2,2,1,0)
for(let i=0;i<128;i++){
  let a=[0n,9n,2n**64n-1n,9n,5n]
  test(a.slice(i%5),a.slice(2),[i&1,i>>1&1,i>>2&1],a.slice((i>>3)%5))
}
const t=loan(6,[11n,33n]),cursor=loan(7,[0]),result=loan(8,[0n])
for(const [n,m,ok] of [[0,1,0],[1,0,0],[1,1,1],[1,1,1],[1,1,0]]){
  v.setUint32(p+60,n,true);v.setUint32(p+68,m,true)
  const before=cursor[0]
  assert.equal(k.laser_ai_abort_next(p+48,p+56,p+64,out),0)
  assert.equal(v.getUint8(out),ok)
  assert.equal(cursor[0],before+ok)
  if(ok)assert.equal(result[0],t[before])
  calls++
}
console.log(calls,'routes')
