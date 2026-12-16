// Independent guard tests on the production wasm ABI.
offset=base
const bad=0xffffffff, absent=0xffffffffffffffffn
const charge=(w,check,n=8)=>{
  const dst=slice(Array(n).fill(77),8)
  const status=call('charges',4,wordList(w),check,dst)
  return [status,Array.from({length:n},(_,i)=>word(dst,i))]
}
for(let k=0;k<8;k++) {
  const w=Array.from({length:16},(_,i)=>BigInt(i+1))
  w[k]=absent
  assert.deepEqual(charge(w,1),[2n,Array(8).fill(77n)])
  const sums=w.slice(0,8).map((v,i)=>(v+w[8+i])&absent)
  assert.deepEqual(charge(w,0),[0n,sums])
}
assert.equal(charge([],1,7)[0],1n)
assert.equal(charge([0],0)[0],1n)
assert.equal(charge([],1)[0],0n)
for(const s of ['a'.repeat(7999),'a'.repeat(8000),'é'.repeat(8001),'a'.repeat(7999)+'🦀a','']){
  offset=base
  assert.equal(call('log_end',4,text(s)),BigInt(Buffer.byteLength([...s].slice(0,8000).join(''))))
}
offset=base
assert.equal(call('log_end',4,slice([255],1)),BigInt(bad))
const spanWord=(start,n)=>BigInt(start)<<32n|BigInt(n)
const ids=[1n,spanWord(1,1),spanWord(2,1)]
function associate(w,mem,ranges,tier,subset,n=3,m=6){
  const mask=buffer(n),tags=buffer(m,4)
  const ok=call('associate',1,text('abc'),wordList(w),wordList(mem),wordList(ranges),tier,subset,mask,tags)
  return [ok,[...data(mask,n)],Array.from({length:m},(_,i)=>data(tags,m*4).readUInt32LE(i*4))]
}
const catalog=[ids[0],10,ids[1],5,ids[2],2]
const input=[catalog,[ids[1],ids[0]],[2,0],1,1]
assert.deepEqual(associate(...input),[1n,[1,1,0],[0,1,0,bad,0,bad]])
assert.deepEqual(associate(catalog,[],[0,0],0,0)[1],[1,0,1])
assert.deepEqual(associate(catalog,[],[0,0],1,0)[1],[0,1,0])
for(const [index,replacement] of [[0,[0]],[0,[0,16]],[0,[4,0]],[0,[spanWord(4,0),0]],[1,[4]],[2,[3]],[2,[spanWord(3,0)]],[3,3],[5,2],[6,5]]){
  const copy=[...input,3,6]; copy[index]=replacement
  assert.equal(associate(...copy)[0],0n)
}
function publish(keys,status,sub=0,inter=0,bounds=[12,10,10,20],badRow=null) {
  offset=base
  let content=''
  const put=s=>{if(s===null)return absent; const at=Buffer.byteLength(content);content+=s;return spanWord(at,Buffer.byteLength(s))}
  const rows=status.flatMap((s,i)=>[put(s),put(keys[i]),0x4000000000000000n,0x3ff0000000000000n,s==='timed-out'?1:0])
  const tags=status.flatMap((_,i)=>[i===7?bad:0,i%2,0])
  if(badRow)badRow(rows,tags)
  const [r,p,a,d]=bounds.map((v,i)=>buffer(v,i===0?8:4))
  const ok=call('record',1,text(content),wordList(rows),slice(tags,4),inter,sub,r,p,a,d)
  if(!ok)return false
  const read=(v,n)=>Array.from({length:n},(_,i)=>data(v,n*4).readUInt32LE(i*4))
  return [Array.from({length:12},(_,i)=>word(r,i)),read(p,Number(word(r,6))),read(a,Number(word(r,7))),read(d,2*Number(word(r,8)))]
}
const keys=['z','b','a','b','a',null,'z','é']
const status=['passed','skipped','failed','timed-out','not_started','awaited','other','awaited']
assert.deepEqual(publish(keys,status,1,1),[[0n,2n,1n,2n,1n,7n,1n,1n,4n,1n,0x4020000000000000n,0x4020000000000000n],[4],[5],[2,2,1,2,0,2,7,1]])
assert.equal(publish([null],['passed'],1)[0][1],1n)
assert.equal(publish([null],['awaited'])[0][0],1n)
assert.equal(publish([],[])[0][0],1n)
for(const b of [[11,8,8,16],[12,7,8,16],[12,8,7,16],[12,8,8,15]])assert.equal(publish(keys,status,0,0,b),false)
for(const f of [r=>r.pop(),(r,t)=>t.pop(),r=>r[0]=absent,r=>r[0]=999,r=>r[1]=999,r=>r[1]=spanWord(999,0),r=>r[4]=2,(r,t)=>t[1]=2])assert.equal(publish(keys,status,0,0,undefined,f),false)
