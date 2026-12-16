// Production owner ABI checks, appended to the common Wasm helpers.
offset=base
const state=buffer(24,8), out=buffer(128), empty=wordList([])
const step=(action,reply)=>call('step',4,action,4,buffer(16),state,out,wordList(reply))
assert.equal(step(0,[]),20n)
assert.equal(step(1,[1,0,0,0,0,0]),11n)
assert.equal(step(1,[2,0,0,0x100000000,1,0]),11n)
assert.equal(step(1,[2,0,0,0xffffffff,0xffffffff,0]),20n)
assert.equal(word(state,2),0xffffffffn)
assert.equal(word(state,3),0xffffffffn)
assert.equal(step(2,[]),20n)
assert.equal(step(1,[3,0,0,0xffffffff,0xffffffff,0]),5n)
assert.equal(step(1,[4,0,0,0xffffffff,0xffffffff,0]),0n)
assert.equal(word(state,11),2n)
const begin=workers=>call('begin',1,workers,buffer(9,8),empty,text(''),empty,buffer(0,4),text(''),text(''),state)
assert.equal(begin(0),0n)
assert.equal(begin(1),1n)
const tops=0xffffffffffffffffn
const source=(names,files)=>call('source',8,text('diff'),text(names),text('abc'),wordList(files),buffer(100),buffer(100),out)
assert.equal(source('d\0x\0',[3,tops]),17n)
const msg=Buffer.from('diffdabcx')
const size=Buffer.alloc(8)
size.writeBigUInt64LE(BigInt(msg.length))
const sha=require('node:crypto').createHash('sha256').update(size).update(msg).digest('hex')
checkText(out,64,sha)
assert.equal(source('d\0x\0',[3]),tops)
assert.equal(source('d\0',[4]),tops)
assert.equal(source('d\0',[3,0]),tops)
const summary=buffer(8,8), pending=buffer(8,4), reds=buffer(8,4)
const miss=0xffffffff
const statuses=slice([0,1,2,3,4,5,6,7],1)
assert.equal(call('summary',1,statuses,slice([1,...Array(7).fill(miss)],4),buffer(8,4),1,1,summary,pending,reds),1n)
assert.deepEqual(Array.from({length:8},(_,i)=>Number(word(summary,i))),[0,2,1,2,1,1,1,1])
assert.equal(data(pending,4).readUInt32LE(),0)
assert.equal(data(reds,4).readUInt32LE(),6)
for(const [a,b,c,want] of [[1,0,0,0],[0,1,1,0],[0,0,1,2],[0,0,0,1]]) {
  assert.equal(call('verify_preparation',4,a,b,c),BigInt(want))
}
for (const [isCheck,line,status] of [[0,'red',2],[1,'red',6],[1,'other',2]]) {
  assert.equal(call('readings',1,wordList([0,0,1,0,5,3]),wordList([3]),text('red'),text(line),slice([isCheck],1),0,0n,77,1,1,1,summary),1n)
  assert.equal(word(summary),BigInt(status))
}
assert.equal(call('failure',4,0,0,0,0,1n,0n,text('red'),text(''),text(''),summary,out),3n)
assert.equal(word(summary),2n)
