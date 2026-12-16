const absent=0xffffffffffffffffn,bad=0xffffffffn
const spanWord=(at,n)=>BigInt(at)<<32n|BigInt(n)
const row=(id,pub,reads)=>[id,absent,0,absent,absent,absent,pub,absent,absent,absent,absent,absent,
  0,reads,0,0,absent,0,0,0,0,0,0,0,0,0,1,1]
const labels=[1n,spanWord(1,1),spanWord(2,1)]
const w=[3,0,0,1,0,...row(labels[0],labels[2],0),...row(labels[1],absent,1),...row(labels[2],absent,0),labels[2]]
function pick({catalog=w,only=[labels[1]],ranges=[1,spanWord(1,1),spanWord(2,1)],members=labels,
  shell=[0,0,0],tier=2,host=1,edgeCap=1,cap=200,short=-1}={}) {
  offset=base
  let seq=0
  const loan=(n,k=4)=>buffer(n-(short===seq++?1:0),k)
  const result=buffer(4,8), dst=buffer(cap), stack=buffer(3,4), selected=buffer(3,4)
  const status=call('resolve',4,wordList(catalog),text('abc'),wordList(members),wordList(ranges),slice(shell,1),
    wordList(only),host,tier,loan(3,8),loan(3),selected,loan(3),loan(6,8),loan(3,8),buffer(edgeCap,4),
    loan(3,1),stack,loan(4),dst,result)
  const read=(view,n)=>Array.from({length:Number(n)},(_,i)=>data(view,4*Number(n)).readUInt32LE(i*4))
  return status===0n?[read(stack,word(result,3)),read(selected,word(result,0)),word(result,1),word(result,2)]:Number(status)
}
assert.deepEqual(pick(),[[0,1],[1],4n,4n])
assert.deepEqual(pick({only:[labels[2]]}),[[2],[2],4n,2n])
assert.equal(pick({only:[]}),6)
assert.equal(pick({only:[0]}),1)
assert.equal(pick({members:[0,1,1]}),1)
assert.equal(pick({only:[0],cap:0}),3)
assert.equal(pick({cap:1}),3)
assert.equal(pick({edgeCap:0}),2)
assert.equal(pick({members:[labels[2],labels[1],labels[2]]}),5)
for(const args of [{only:[4]},{tier:3},{host:2},{catalog:[]},{catalog:[1,0,0,0,0]},{shell:[2,0,0]},
  {ranges:[1,1,4]},{members:[0,labels[1],1]},{members:[1,2,4]},{shell:[]},...Array.from({length:7},(_,short)=>({short}))]){
  assert.equal(pick(args),4,require("util").inspect(args))
}
offset=base
const dst=buffer(256)
for(const [s,quoted] of [['',''],['a\t\n','a\\t\\n'],['\0','\\0'],['\x01','\\u{1}'],['é','é'],['\u{200b}','\\u{200b}'],['🦀','🦀'],['"','\\"'],['\\','\\\\']]){
  const want='--tier takes hourly, daily or all, not "'+quoted+'"'
  const n=call('tier_error',4,text(s),dst)
  checkText(dst,n,want)
  assert.equal(call('tier_error',4,text(s),buffer(Number(n)-1)),bad)
}
assert.equal(call('tier_error',4,slice([255],1),dst),bad)
checkText(dst,call('record_stem',4,text('rev'),text(''),wordList([]),buffer(0),dst),'rev-e3b0c44298fc1c14')
assert.equal(call('record_stem',4,text('rev'),text('a'),wordList([1]),buffer(8),dst),bad)
