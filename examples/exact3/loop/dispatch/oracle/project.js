// Replay captured positions through an equivalent command membership
// projection. Include duplicate members and an earlier overwritten row.
for (const raw of lines) {
  const [kind,w,s,positions]=JSON.parse(raw,(_,v,ctx)=>typeof v==='number' && Number.isInteger(v) && !Number.isSafeInteger(v) ? BigInt(ctx.source) : v)
  if(kind!=='select') continue
  offset=base
  const ids=positions.map((_,i)=>w[5+28*i])
  const known=positions.filter(x=>x!==0xffffffff)
  const commands=[],members=[]
  for(let i=0;i<=Math.max(-1,...known);i++) {
    const start=members.length
    ids.forEach((id,j)=>{
      if(positions[j]===i || (i===0 && positions[j]!==0xffffffff)) members.push(id)
    })
    commands.push(BigInt(start)<<32n|BigInt(members.length-start))
  }
  const dst=buffer(ids.length,4)
  assert.equal(call('positions',1,text(s),wordList(ids),wordList(members),wordList(commands),dst),1n)
  assert.deepEqual(ids.map((_,i)=>data(dst,ids.length*4).readUInt32LE(i*4)),positions)
}
for (const set of [[],['a'],['z','a','b','a'],['abc','ab','a','a','ab','abc'],['z','a','á','a','😀','']]) {
  offset=base
  let start=0n
  const names=set.map(x=>{
    const count=BigInt(Buffer.byteLength(x))
    const row=start<<32n|count
    start+=count
    return row
  })
  const dst=buffer(set.length,4)
  const n=Number(call('targets',4,text(set.join('')),wordList(names),dst))
  const want=[...new Set(set)].sort((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b)))
  assert.equal(n,want.length)
  assert.deepEqual(want.map((_,i)=>set[data(dst,set.length*4).readUInt32LE(4*i)]),want)
}
offset=base
const result=buffer(3,8)
for (const flags of [[],[0],[1],[5],[6],[5,6,0,1]]) {
  for (const value of [0n,1n,500000000n,1000000000n,0xffffffffffffffffn]) {
    const sum=BigInt(flags.length+flags.filter(x=>x>1).length)*value
    const waits=1+3*flags.length+2*flags.filter(Boolean).length
    assert.equal(call('bound',1,wordList(Array(2*flags.length).fill(value)),slice(flags,1),result),1n)
    assert.deepEqual([word(result),word(result,1),word(result,2)],[sum/1000000000n,sum%1000000000n,BigInt(waits*30)])
  }
}
for (const flags of [[2],[3],[4],[7],[255]]) assert.equal(call('bound',1,buffer(2,8),slice(flags,1),result),0n)
assert.equal(call('end',1,1n,0xffffffffffffffffn,result),0n)
assert.equal(call('end',1,0n,0xffffffffffffffffn,result),1n)
