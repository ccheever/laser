// With nonempty text the integer 2 is a valid byte span, yet it
// must be rejected in every Boolean slot.
at=base
const zero=Array(19).fill(0)
for(const j of [5,6,7,13,16,18])zero[j]=none
function blank(w){
  return call('environment',text('ab'),slice(w,8),0,0,slice(Buffer.alloc(1024)))
}
assert.equal(blank(zero),642)
for(const j of [2,8,9,10,11,15,17]){
  const w=zero.slice()
  w[j]=2
  assert.equal(blank(w),0xfffffffe)
}
