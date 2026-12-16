const raw=[4096n,0n,bits(5),bits(2),bits(1),0n,0n,1n,bits(8),bits(4),bits(3),1n,0n,0n,bits(9),bits(3),bits(5),2n]
const out=zero(17),seconds=zero(8),priority=zero(6),writers=zero(3,4)
const run=(r=raw,f=[0n,0n,bits(7)],e=[0n,2n,0n],n=[15n,15n],d=out,s=seconds,p=priority,w=writers)=>
  call('views',4,slice(r,8),slice(f,8),slice(e,8),slice(n,8),text('build-directory'),d,s,p,w)
const check=(p,x)=>assert.deepEqual(x.map((_,i)=>word(p,i)),x.map(bits))
assert.equal(run(),1n)
assert.equal(small(writers),1)
check(seconds,[2,7,7,1,2,0,0,1])
check(priority,[5,8,9,5,0,0])
assert.equal(run(raw,[],[0n,1n,0n],[14n]),0n)
check(seconds,[2,7,9,1,2,0,0,1])
assert.equal(run(raw,[],[0n,1n,0n],[15n]),1n)
assert.equal(run(raw,[],[0n,1n,1n],[15n]),2n)
assert.equal(small(writers,1),2)
assert.equal(run([],[],[],[]),0n)
for(const args of [[raw.slice(1)],[raw,[0n]],[raw,[],[0n]],[raw,[],[0n,3n,0n]],
  [raw,[],[0n,1n,0n],[16n]],[[32768n,...raw.slice(1)]],
  [raw,[],undefined,undefined,zero(16)],[raw,[],undefined,undefined,out,zero(7)],
  [raw,[],undefined,undefined,out,seconds,zero(5)],[raw,[],undefined,undefined,out,seconds,priority,zero(2,4)]])
    assert.equal(run(...args),none)
