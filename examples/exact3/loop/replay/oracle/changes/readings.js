const record=(span,t=1,e=0n)=>[span,absent,bits(t),0n,e]
const keys=text('ba')
const raw=slice([...record(1n),...record(4294967297n,3),...record(1n,2,1n)],8)
const index=slice([1n,1n,absent,0n,0n,2n],8)
assert.equal(call('compact',1,keys,raw,index),1n)
assert.equal(word(raw,2),bits(3))
assert.equal(word(raw,7),bits(1))
assert.deepEqual([word(index),word(index,3)],[0n,1n])
const ids=slice([...record(1n),...record(4294967297n),...record(1n),...record(8589934593n)],8)
const result=zero(4,4), missing=zero(4,4)
const assign=(n=4)=>call('assign',4,keys,raw,index,text('xab'),ids,zero(12),result,zero(n,4))
assert.equal(assign(3),none)
assert.equal(call('assign',4,keys,raw,index,text('xab'),ids,zero(12),result,missing),1n)
assert.deepEqual([0,1,2,3].map(i=>small(result,i)),[0xffffffff,0,0xffffffff,1])
assert.equal(small(missing),0)
for(const [items,list] of [[[],[0n,0n,0n]],[[0n],[]],[record(0n),[0n]], [record(0n),[1n,0n,0n]],
  [record(0n,1,2n),[0n,0n,0n]],[record(3n),[0n,0n,0n]],[[0n,3n,0n,0n,0n],[0n,0n,0n]]]){
  assert.equal(call('compact',1,keys,slice(items,8),slice(list,8)),0n)
}
const dst=zero(1024,1)
assert.equal(call('writer_error',4,text('s'),2n,2n,dst),0n)
assert.equal(call('writer_error',4,text('s'),3n,2n,zero(3,1)),none)
const size=call('writer_error',4,text('s'),3n,2n,dst)
assert.equal(string(dst,size),'[s] 3 shared writers above the 2 writer ceiling; append [1, "Name the rows that add shared writers"] to [s].grow')
const diag=(tag,value=0n,narrow=false)=>string(dst,call('diagnostic',4,tag,text('a'),text('b'),3,2,value,narrow,dst))
assert.equal(diag(3),'keep exactly one of a and b; neither exists')
assert.equal(diag(4),'keep exactly one of a and b; both exist')
assert.equal(diag(5),'a: b')
assert.equal(diag(6),'restore base timing line 3; retain every existing line as a prefix')
assert.equal(diag(50,bits(-1)),'a:3: record finite seconds from 0 through 86400 seconds, got -1')
assert.equal(diag(51,bits(86401)),'a:3: record finite build_seconds from 0 through 86400 seconds, got 86401')
assert.match(diag(52,0n,true),/2147483648/)
assert.match(diag(52),/4503599627370496/)
const labels=['EOF while parsing a list','EOF while parsing an object','EOF while parsing a string','EOF while parsing a value',
'expected `:`','expected `,` or `]`','expected `,` or `}`','expected ident','expected value','invalid escape','invalid number',
'number out of range','invalid unicode code point','control character (\\u0000-\\u001F) found while parsing a string',
'key must be a string','lone leading surrogate in hex escape','trailing comma','trailing characters','unexpected end of hex escape','recursion limit exceeded']
labels.forEach((label,i)=>assert.equal(diag(i+16),'a:3: '+label+' at line 1 column 2'))
assert.equal(call('diagnostic',4,3,text('a'),text('b'),1,1,0n,false,zero(513,1)),0n)
assert.equal(call('diagnostic',4,3,text('a'),text('b'),1,1,0n,false,zero(514,1)),BigInt(diag(3).length))
