offset=base
function limits(d,w,b,m=1,p=0,t='build:apple-catalogue',xs=[21],cap=2){
  const dst=buffer(cap,8)
  const code=call('allowance',4,d,w,b,m,p,text(t),wordList(xs),dst)
  return code===0n?[word(dst),word(dst,1)]:Number(code)
}
const cold=5400000000000n,floor=3600000000000n,cap=345600000000000n
assert.deepEqual(limits(0,0,0),[cold,floor])
assert.deepEqual(limits(0,0,0,1,1,'build:apple-cataloguE'),[floor,cold])
assert.deepEqual(limits(0,0,0,1,0,'build:apple-catalogue!',[22]),[floor,floor])
assert.deepEqual(limits(NaN,Infinity,NaN),[cap,cap])
assert.deepEqual(limits(NaN,NaN,0),[cold,cap])
assert.deepEqual(limits(1001,NaN,0),[cold,4004000000000n])
assert.deepEqual(limits(-Infinity,1000,-Infinity,0),[cold,floor])
assert.deepEqual(limits(-0,Number.MIN_VALUE,-0),[cold,floor])
assert.equal(limits(-1,-Infinity,0),2)
assert.equal(limits(0,0,-Number.MIN_VALUE),2)
assert.equal(limits(0,0,0,1,0,'',[],1),1)
assert.equal(limits(0,0,0,1,0,'',[1]),1)
for(const [a,b,c,d,y] of [[1,2,10,2,1],[2,1,2,10,0],[2,2,0,1,1],[2,2,1,1,0],[2,2,2,1,0]]){
  assert.equal(call('extend',1,BigInt(a),BigInt(b),c,d),BigInt(y))
}
function option(src,s,maximum=100n,n=26,slots=1){
  const a=buffer(slots,8),dst=buffer(n)
  const code=call('option',4,src,text('x'),text(s),maximum,a,dst)
  if(code===2n)return data(dst,Number(word(a))).toString()
  return code===0n?word(a):Number(code)
}
assert.equal(option(0,'+100'),100n)
assert.equal(option(0,'1'),1n)
assert.equal(option(0,'101'),'x needs a positive integer')
assert.equal(option(0,'0'),'x needs a positive integer')
assert.equal(option(0,'0',0n,25),3)
assert.equal(option(1,''),1)
assert.equal(option(2,'bad'),'x: bad')
assert.equal(option(2,'bad',0n,5),3)
assert.equal(option(3,''),3)
assert.equal(option(0,'1',1n,1,0),3)
