// Additional checks for each surviving fault in the bounded sweep.
at=base
names=''
const member=slice(['other/Cargo.toml','member','member/custom.rs','leaf','bin'].map(token),8)
for(const [manifest,expected] of [['other/Cargo.toml',3],['member/Cargo.toml',3],['absent/Cargo.toml',1]]){
  const cmd='cargo test --manifest-path '+manifest+' --bin leaf'
  const log='Running unittests custom.rs (leaf-000)\n'+passed
  assert.equal(call('evidence',text(cmd),text(log),1,text(names),member,slice(Buffer.alloc(512)),slice({length:256},8)),expected)
}
const pair='bun test abun test x\0y'
for(const space of [pair.length, pair.length-1]){
  const data=slice(Buffer.alloc(64)), rows=slice({length:64},8), dst=slice(Buffer.alloc(space))
  const n=call('chain',text('bun test a && bun test x\0y'),data,rows,dst,slice({length:2},4))
  assert.equal(n,space===pair.length?2:0xffffffff)
  if(n===2) assert.equal(read(dst,space),pair)
}
// Stop at every byte boundary, including the separator after "cargo".
const keyJSON='[null,["cargo","test"],{},[]]'
for(let size=0;size<=keyJSON.length;size++){
  at=base
  const dst=slice(Buffer.alloc(size))
  const n=call('key',text('cargo test'),text(''),0,slice(Buffer.alloc(128)),slice({length:64},8),dst)
  assert.equal(n,size===keyJSON.length?size:0xffffffff)
  if(n===size) assert.equal(read(dst,n),keyJSON)
}
for(const [root,reported,file,err,expected] of [
  ['/r/','/r/a/Cargo.toml',1,0,0],['/r','/ra/Cargo.toml',1,0,1],
  ['/r','/r/a/Cargo.toml',1,1,1],['/r','/r/a/Cargo.toml',0,0,1],
  ['/r','/r/a/Cargo.toml',1,0,1]
]){
  const lens=Buffer.from(initial)
  lens.writeBigUInt64LE(BigInt(root.length))
  const payload=Buffer.concat([lens,Buffer.from(root+'a/Cargo.tomla/Cargo.toml\0')])
  const {send,get}=scenario(3,payload)
  assert.equal(send(0),6)
  assert.equal(send(1,1,1,0,'/r/a/Cargo.toml'),12)
  const next=send(1,2,1,0,JSON.stringify({root:reported}))
  if(reported==='/ra/Cargo.toml') assert.equal(next,0)
  else {
    assert.equal(next,6)
    assert.equal(send(1,3,file,err,expected && file && !err?'/r/b/Cargo.toml':'/r/a/Cargo.toml'),0)
  }
  assert.equal(get(15),expected)
}
const rootStart=fs.readFileSync('oracle/wrapper-debug.txt','utf8').indexOf("'/root")
for(const size of [0,rootStart,rootStart+1,rootStart+2,rootStart+4]){
  at=base
  assert.equal(call('script',1,text("/root's checkout"),text('dir'),text('cargo'),1,1,slice(Buffer.alloc(size))),0xffffffff)
}
at=base
const lone=slice([0,0],8)
assert.equal(call('counts',text('build\r'),lone),1)
assert.equal(word(lone,0),0n)
assert.equal(call('documentation',text('a'),1,slice(Buffer.alloc(1))),0xffffffff)
for(const i of [0,1,2,3,6,7,8,9]){
  const w=[1,0,0,0,0,0, 1,0,0,1,0,0]
  w[i]=i%6<2?2:1n<<32n
  assert.equal(call('accumulate',slice(w,8),1,0,1),2)
}
const whole=[1,0,0,0,none,none, 1,0,0,1,1,1]
const wrapped=slice(whole,8)
assert.equal(call('accumulate',wrapped,1,0,1),2)
assert.equal(word(wrapped,4),none)
assert.equal(call('accumulate',wrapped,1,0,0),0)
assert.equal(word(wrapped,4),0n)
assert.equal(word(wrapped,5),0n)
assert.equal(call('accumulate',wrapped,0,0,1),2)
assert.equal(call('accumulate',wrapped,2,0,1),2)
assert.equal(call('accumulate',slice(whole.concat(0),8),1,0,1),2)
at=base
assert.equal(call('plan',text('cargo build'),0,1,0,slice(Buffer.alloc(64)),slice({length:32},8),slice(Buffer.alloc(4))),none-1n)
at=base
// The pool's first name cannot declare an exclusive resource.
assert.equal(call('private_targets',text('early-target'),slice([none,0,1,0,12],8),slice({length:4},8)),0)
assert.equal(call('private_targets',text('last'),slice([4,0,0,0],8),slice({length:2},8)),2)
