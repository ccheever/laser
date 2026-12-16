// Retain the publication cursors and order, not just success/failure.
const trim=zero(2,4)
assert.equal(call('prefix',4,text(a),text(a.trimEnd()),trim),0n)
assert.deepEqual([small(trim),small(trim,1)],[1,a.length-1])
const ids=zero(6,4), slotsOut=zero(1)
assert.equal(call('targets',4,slice([0,1,3,0,2,3],1),slice([0n,0n,3n,0n,0n,7n],8),ids,slotsOut),2n)
assert.deepEqual([small(ids),small(ids,1),word(slotsOut)],[1,4,3n])
assert.equal(call('project_rows',4,slice([1024n,0n,one,two,one,0n],8),proj),0n)
assert.equal(word(proj),1n)
assert.equal(call('durations',1,slice([one,two],8),three,true,zero(2)),0n)
const durations=zero(3)
assert.equal(call('durations',1,slice([one,two],8),three,true,durations),1n)
assert.equal(word(durations,2),three)
const growth=zero(1)
assert.equal(call('overrun',4,two,two,1n,growth),2n)
assert.equal(word(growth),1n)
for(const [rn,info,room,code] of [[5,2,a.length,0n],[4,2,a.length,3n],[5,1,a.length,3n],[5,2,a.length-1,3n]]) {
  assert.equal(call('decode',4,text(a),zero(room,1),zero(rn),zero(info,4)),code)
}
assert.equal(call('early_target',1,12n,zero(63,1)),0n)
const prepareParts=slice([1n,4294967297n,nil],8), digest=zero(64,1)
assert.equal(call('directory',4,prepareParts,text('ab'),zero(26,1),digest),0n)
const sha=require('node:crypto').createHash('sha256')
for(const item of ['a','b','']){
  const length=Buffer.alloc(8)
  length.writeBigUInt64LE(BigInt(item.length))
  sha.update(length).update(item)
}
assert.equal(unpack(digest,64n),sha.digest('hex'))
assert.equal(call('conflicts',4,text(''),text(''),text(''),text(a+a),false,
  zero(100,1),zero(10),zero(6),zero(2)),0xffffffffn)
for(const found of [0n,1n]){
  const state=zero(18), buf=zero(600,1)
  input[0]=2
  const data=slice(input,1)
  assert.equal(call('step',4,0,1,data,state,buf,zero(0)),6n)
  for(const seq of [1n,2n]) {
    const reply=slice([seq,found,0n,0n,0n,0n],8)
    assert.equal(call('step',4,1,1,data,state,buf,reply),seq===1n?6n:0n)
  }
  assert.equal(word(state,11),1n)
  assert.equal(word(state,16),found+3n)
}
const printed=call('report',4,text('x'),false,4,2n,1n,1n,fmt)
assert.equal(unpack(fmt,printed),'[x] 2 shared writers above the 1 writer ceiling; append [1, "Name the rows that add shared writers"] to [x].grow')
for(const cap of [0n,1n]){
  const report=zero(5), seconds=slice([one],8)
  assert.equal(call('ceiling',4,zero(9),zero(0),text(''),zero(2,4),zero(0,4),seconds,
    zero(0,1),18,false,true,cap,zero(1,1),zero(1,4),zero(1,4),zero(1),zero(3),report),cap?0n:3n)
  assert.equal(word(seconds),one)
  if(!cap) assert.deepEqual([1,2,3,4].map(i=>word(report,i)),[1n,one,0n,1n])
}
const firstIds=zero(3,4)
assert.equal(call('first',1,text('ab'),slice([1n,nil,0n,0n,0n,4294967297n,nil,0n,0n,0n,1n,nil,0n,0n,0n],8),
  zero(9),firstIds),1n)
assert.deepEqual([0,1,2].map(i=>small(firstIds,i)),[0,1,0])
