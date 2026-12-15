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
  const effects=[0,0,0,0,0]
  for(let i=0;i<s[9]*4;i+=4){
    if(side[i])effects[side[i]-1]++
    if(side[i]===3){
      const read=id=>mem.toString('utf8',base(13)+ranges[2*id],base(13)+ranges[2*id+1])
      assert.equal(read(side[i+2]),'write `case _ =>` for the default match arm')
      assert.equal(read(side[i+3]),'case _')
    }
  }
  assert.deepEqual(effects,effects.map(()=>get()))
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
    if(op===0){
      const bits=answer.readBigUInt64LE(off)
      if(bits===0x7ff8000000000000n)assert((BigInt(value)&0x7fffffffffffffffn)>0x7ff0000000000000n)
      else assert.equal(BigInt(value),bits)
      off+=8
      return
    }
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
function surface(input,answer){
  const word=i=>answer.readUInt32LE(4*i)
  const mode=word(0)
  mem.set(input,base(0))
  assert.equal(api.laser_cs_lex(loan(0,input.length),2,3,17,1,loan(1),loan(2),loan(3),loan(4,65536),loan(5),ret),0)
  assert.equal(u(0),0)
  const words=loan(2,u(3)*11), text=loan(4,u(5)), q=views[7]
  q.fill(0)
  if([3,6].includes(mode)){
    q[0]=1
    q[23]=views[2][1]
    q[25]=views[2][3]
  }
  mem.set(Buffer.from('text'),base(8))
  let count=0
  for(let step=0;;step++){
    assert(step<100)
    assert.equal(api.laser_cs_ex_next(mode,words,text,loan(8,4),loan(7),loan(16),ret),0)
    const op=u(1)
    if(!u(0)&&op===6)assert.equal(q[27],37*256)
    if(!u(0)&&op===7)assert.equal(q[27],35*256)
    if(!u(0)&&[11,12].includes(op))assert.equal(q[27],38*256+6)
    if(u(0)||op===0||op===11)break
    if([4,10,24,28,36].includes(op))q[0]++
    if(op===44)q[0]+=2
    if([10,15,17].includes(op))count++
    if(!q[8]){
      if(mode===1&&op===6||[7,25,26].includes(op))count++
      if(op===24)count+=100
    }
    if([8,12,18,31,32,42,45].includes(op)){count++;break}
    if(op===19){
      count=2
      assert.deepEqual([q[6],q[7],q[14],q[15]],[4,5,6,7].map(word))
      break
    }
    if(op===20){
      count=q[5]
      for(let i=0;i<q[5];i++)if(q[32+i]===q[4])count+=100*(i+1)
      break
    }
    if(op===43){count=2;break}
  }
  assert.equal(u(0),word(2))
  assert.equal(q[0],word(1))
  if(u(0)){
    assert.deepEqual([...q.slice(23,27)],[3,4,5,6].map(word))
    assert.deepEqual(mem.subarray(base(16),base(16)+q[27]).toString(),answer.subarray(28).toString())
  }else assert.equal(count,word(3))
}
let extra=0, failed=0
for(const line of fs.readFileSync('surface.out','utf8').trimEnd().split('\n')){
  const [a,b]=line.split(' ').map(x=>Buffer.from(x,'hex'))
  try{surface(a,b)}catch(e){console.error(a.toString(),e.message);failed++}
  extra++
}
assert.equal(failed,0)
console.log(extra,'wasm surface cases')

// Additional larger programs exceed the small fixed stores in the
// three-arm test helper. The production Wasm loans are large enough.
const {execFileSync}=require('node:child_process')
const input=execFileSync('python3',[require('node:path').join(__dirname,'seeded.py')])
const answers=execFileSync('./grammar',[],{input,maxBuffer:8*1024*1024})
fs.writeFileSync('seeded.out',answers)
const lines=answers.toString().trimEnd().split('\n')
assert.equal(lines.length,input.toString().trimEnd().split("\n").length)
for(const line of lines){
  const [a,b]=line.split(' ').map(x=>Buffer.from(x,'hex'))
  try{compare(a,b)}catch(e){console.error(a.toString());throw e}
}
console.log(lines.length,'wasm seeded cases')
