{
offset=base
const q=0x7ff8000000000042n,s=0x7ff0000000000042n,inf=0x7ff0000000000000n
const out=slice(Array(7).fill(0n),8)
for(const [a,b,want] of [[s,0n,q],[q,0n,q],[inf,0n,inf],[1n,0n,1n],[0n,s,q],[0n,q,q],[0n,inf,inf]]){
  assert.equal(call('project_rows',4,slice([0n,1n,0n,a,b,0n],8),out),0n)
  assert.equal(word(out,1),want)
  assert.equal(word(out,2),want)
}
}
