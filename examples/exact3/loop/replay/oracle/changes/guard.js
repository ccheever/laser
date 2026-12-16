// A partial job and an extra whole job are both invalid even when the
// duration vector and all other loans describe a valid single row.
offset=base
const invalidJobs=(n,count)=>call('simulate',4,zero(n),zero(0),text(''),zero(count+1,4),zero(0,4),
  zero(count),zero(count,1),2,false,true,zero(count,1),zero(count,4),zero(count,4),zero(count),zero(count*3),zero(4))
assert.equal(invalidJobs(9,1),0n)
assert.equal(invalidJobs(10,1),4n)
assert.equal(invalidJobs(18,1),4n)
assert.equal(invalidJobs(0,0),4n)
for(const x of [1n,bits(0.5),bits(1)]){
  const growth=zero(1)
  assert.equal(call('overrun',4,x,0n,0n,growth),1n)
  assert.equal(word(growth),1n)
}
