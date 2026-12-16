// Feed each original refusal call through the raw declarations and
// compare every published Output field. Also test every truncation.
function entry(s){
  const b=Buffer.from(s),n=Buffer.alloc(4)
  n.writeUInt32LE(b.length)
  return Buffer.concat([n,b])
}
const one=Buffer.from([1,0,0,0])
function member(root,dir,src,name,kind) {
  return Buffer.concat([entry(root),entry(dir),one,entry(src),entry(name),Buffer.of(1),one,entry(kind)])
}
const fixtures=fs.readFileSync('oracle/verdict.jsonl','utf8').trim().split('\n')
function publish(line,log,raw,block,orig=[1,0,0,27,1,2],cap=256,count=1024,scratch=4096){
  at=base
  const output=slice(orig,8),dst=slice(Buffer.alloc(cap))
  const n=call('publish',text(line),text(log),slice(raw),+block,output,dst,slice(Buffer.alloc(scratch)),slice({length:scratch},8),slice({length:count},8))
  const state=orig.map((_,i)=>Number(word(output,i)))
  if(n===4||n===5)assert.deepEqual(state,orig)
  return [n,state,n<=cap?read(dst,n):'']
}
for(const s of fixtures){
  const [,line,[log,blocking,success,known,passed,code,after]]=JSON.parse(s)
  const raw=Buffer.concat(known.map(([manifest,path,name,kind])=>member(manifest,'',path,name,['','lib','bin','example','test','bench'][kind??0])))
  const prior=[+success,0,passed?(code??0xffffffff):0,27,23,29]
  const [n,state,msg]=publish(line,log,raw,blocking,prior)
  assert.equal(n,Buffer.byteLength(after)-Buffer.byteLength(log))
  assert.deepEqual(state,[+passed,0,code??0xffffffff,27,23,29])
  assert.equal(log+msg,after)
  if(n)assert.equal(publish(line,log,raw,blocking,prior,n-1)[0],4)
}
const raw=member('side/Cargo.toml','lib','lib/custom.rs','leaf','bin')
const command='cargo test --manifest-path lib/Cargo.toml --bin leaf'
const log='Running unittests custom.rs (leaf-000)\ntest result: ok. 1 passed; 0 failed;\n'
assert.equal(publish(command,log,raw,true,undefined,256,10)[0],0)
assert.equal(publish(command,log,raw,true,undefined,256,9)[0],4)
assert.equal(publish(command,log,raw,true,undefined,256,10,0)[0],4)
for(let i=1;i<raw.length;i++)assert.equal(publish(command,log,raw.subarray(0,i),true)[0],5)
for(let i=0;i<raw.length;i++){
  const corrupt=Buffer.from(raw)
  corrupt[i]=255
  assert.equal(publish(command,log,corrupt,true)[0],5)
}
const failed=[0,1,9,1,20,10]
assert.deepEqual(publish(command,log,raw,true,failed),[0,failed,''])
for(const [index,value] of [[0,2],[1,2],[2,4294967296],[3,4294967296]]){
  const row=[1,0,0,27,23,29]
  row[index]=value
  assert.equal(publish(command,log,raw,true,row)[0],5)
}
for(const k of ['custom-build','lib','bin','test']){
  const r=member('side/Cargo.toml','lib','lib/custom.rs','leaf',k)
  assert.equal(publish(command,log,r,true)[0]===0,k==='bin')
}
assert.equal(publish(Buffer.of(255),log,raw,true)[0],5)
assert.equal(publish(command,Buffer.of(255),raw,true)[0],5)
console.log('Output vectors',fixtures.length)
