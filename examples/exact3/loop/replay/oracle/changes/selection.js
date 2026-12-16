const a=1n,b=4294967297n
const unit=(id,gate)=>[id,absent,id,...Array(9).fill(absent),0n,0n,0n,0n,absent,...Array(9).fill(0n),gate,0n]
const w=[2n,0n,0n,0n,0n,...unit(a,2n),...unit(b,1n)]
const rows=zero(12),members=zero(4,4)
const select=(ids,ranges,catalog=w,out=rows,dst=members)=>call('members',4,slice(catalog,8),text('ab'),
  slice(ids,8),slice(ranges,8),out,dst)
assert.equal(select([b,a,b,b],[3n,12884901889n,0n]),0n)
assert.deepEqual([0,1,2].map(i=>small(members,i)),[0,1,1])
assert.deepEqual([0,1,4,5,8,9].map(i=>word(rows,i)),[2n,0n,8589934593n,1n,12884901888n,none])
assert.equal(select([b],[1n],w,zero(3)),1n)
assert.equal(select([b],[1n],w,zero(4),zero(0,4)),3n)
assert.equal(select([b],[1n],w,zero(4),zero(1,4)),0n)
assert.equal(select([b],[1n],[]),1n)
assert.equal(select([3n],[1n]),1n)
assert.equal(select([b],[2n]),1n)
const dst=zero(5,4)
const choose=(flags,early,ends,out=dst)=>call('compilation',4,slice(flags,4),slice(early,1),slice(ends,4),out)
assert.equal(choose([1024,1025,1025,1025,1027,1057,1089,1],[0,1,0,0,0,0,0,0],[1,3,5,6,7,8,9,10]),5n)
assert.deepEqual([0,1,2,3,4].map(i=>small(dst,i)),[0,1,4,5,6])
for(const [f,e,r] of [[[1],[],[1]],[[1],[0],[]],[[1],[2],[1]],[[32768],[0],[1]],
  [[1,1],[0,0],[2,1]],[[1024],[0],[5]]]) assert.equal(choose(f,e,r),0n)
assert.equal(choose([],[],[],zero(0,4)),0n)
assert.equal(choose([],[],[]),1n)
assert.equal(choose([32767],[1],[0]),1n)
const dirs=(ids,n=ids.length)=>call('directories',4,text('ab'),slice(ids.flatMap(x=>[x,absent,0n,0n,0n]),8),zero(3*n),zero(n,4))
assert.equal(dirs([a,b,a,b]),3n)
assert.equal(dirs([b,b]),2n)
assert.equal(dirs([b,a]),0n)
assert.equal(dirs([b],0),none)
