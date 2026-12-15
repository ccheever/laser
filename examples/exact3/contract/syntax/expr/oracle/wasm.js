const assert = require('node:assert/strict')
const fs = require('node:fs')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('joined.wasm'))).exports
const heap=api.memory.grow(64)*65536
const mem=Buffer.from(api.memory.buffer)
const slice=(at,ptr,b,size)=>{
  mem.writeUInt32LE(ptr,at)
  mem.writeUInt32LE(b.length/size,at+4)
  mem.set(b,ptr)
  return at
}
let n=0
for(const line of fs.readFileSync('vectors.txt','utf8').trimEnd().split('\n')){
  const [a,b,c]=line.split(' ').map(x=>Buffer.from(x,'hex'))
  const words=slice(heap,heap+64,a,4)
  const text=slice(heap+8,heap+65536,b,1)
  for(let i=0;i<c.length;i++)for(let mode=0;mode<5;mode++){
    assert.equal(api.laser_cs_ex_look(mode,i,words,text,heap+16),0)
    assert.equal(mem[heap+16],(c[i]>>mode)&1)
    n++
  }
}
console.log(n,'wasm observations')
const ptr=i=>heap+16*i
const base=i=>heap+65536*(i+1)
const views=Array.from({length:20},(_,i)=>new Uint32Array(api.memory.buffer,base(i),16384))
const loan=(i,n=16384)=>{
  mem.writeUInt32LE(base(i),ptr(i))
  mem.writeUInt32LE(n,ptr(i)+4)
  return ptr(i)
}
const ret=ptr(40)
const u=i=>mem.readUInt32LE(ret+4*i)
function compare(input,answer) {
  mem.set(input,base(0))
  const a=loan(2), b=loan(4,65536), raw=loan(1), stack=loan(5)
  assert.equal(api.laser_cs_lex(loan(0,input.length),2,3,17,1,raw,a,loan(3),b,stack,ret),0)
  assert.equal(u(0),0)
  assert.equal(u(4),0)
  const count=u(3)
  assert.equal(api.laser_cs_ex_expand(count,u(5),a,b,loan(6,65536),raw,stack,ret),0)
  assert(u(0)>0)
  const [tokens,s,rows,,ranges,,edges,,side,events]=[views[2],...views.slice(7,16)]
  const cells=new BigUint64Array(api.memory.buffer,base(9),8192)
  const word=i=>answer.readUInt32LE(i*4)
  s.fill(0)
  s[0]=Number(word(0)===2)
  s[1]=count
  s[7]=1
  assert.equal(api.laser_cs_ex_parse(word(0),loan(2,u(0)*11),loan(4,u(1)),loan(7),loan(8),loan(9,8192),loan(10),loan(11),loan(12),loan(13),stack,loan(14),loan(15),loan(16),ret),0)
  assert.deepEqual([s[0],s[2],s[3],s[4],s[5],s[7],u(0),...s.slice(10,15)],Array.from({length:12},(_,i)=>word(i+1)))
  let off=52
  const get=()=>{off+=4;return answer.readUInt32LE(off-4)}
  for(let i=0;i<4*s[7];i++)assert.equal(events[i],get())
  let occ=0
  for(let j=0;j<s[9]*4;j+=4){
    if(side[j]||side[j+1]>s[5])continue
    assert.equal(side[j+1],++occ)
    for(const t of [side[j+2],side[j+3]])for(let k=1;k<=4;k++)assert.equal(tokens[t*11+k],get())
  }
  assert.equal(occ,s[5])
  function node(value){
    const op=answer[off++], id=Number(value)
    if(op===0){assert.equal(BigInt(value),answer.readBigUInt64LE(off));off+=8;return}
    if(op===3){
      const at=id*4
      assert.equal(rows[at],answer[off++])
      assert.equal(rows[at+1],answer[off++])
      assert.equal(rows[at+3]-rows[at+2],answer[off++])
      for(let j=rows[at+2];j<rows[at+3];j++)node(cells[j])
    }else{
      const start=ranges[id*2],end=ranges[id*2+1]
      assert.equal(end-start,get())
      if(op===1){
        assert.deepEqual(mem.subarray(base(13)+start,base(13)+end),answer.subarray(off,off+end-start))
        off+=end-start
      }else for(let j=start;j<end;j++)node(edges[j])
    }
  }
  if(!u(0))node(u(1))
  else{
    assert.deepEqual(mem.subarray(base(16),base(16)+s[14]),answer.subarray(off))
    off+=s[14]
  }
  assert.equal(off,answer.length)
}
let cases=0
for(const line of fs.readFileSync('grammar.out','utf8').trimEnd().split('\n')){
  const [a,b]=line.split(' ').map(x=>Buffer.from(x,'hex'))
  try{compare(a,b)}catch(e){console.error(a.toString());throw e}
  cases++
}
console.log(cases,'wasm grammar cases')
