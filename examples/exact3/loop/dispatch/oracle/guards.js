// Run after wasm.js. A trap on a malformed loan is a test failure.
offset=base
const bad=0xffffffffffffffffn
assert.equal(call('closure',8,wordList([1]),buffer(0,4),slice([0],4),buffer(1),buffer(1,4)),bad)
assert.equal(call('commands',4,wordList([0,0,0,0,0]),text(''),wordList([]),0,0,buffer(6,4)),0xffffffffn)
assert.equal(call('wrapper',1,text('invalid-web-chrome')),0n)
assert.equal(call('preparation',4,0,0,0,0,0,0),1n)
assert.equal(call('preparation',4,1,0,0,0,0,1),5n)
assert.equal(call('preparation',4,1,0,1,0,0,0),6n)
const selections=lines.map(l=>JSON.parse(l,(_,v,ctx)=>typeof v==='number' && !Number.isSafeInteger(v) && Number.isInteger(v) ? BigInt(ctx.source) : v)).filter(v=>v[0]==='select')
for (const [,w,s,p,sh,names,host,tier,answer] of selections) {
  offset=base
  if (typeof answer==='string') {
    const args=[wordList(w),text(s),slice(p,4),slice(sh,1),wordList(names),host,tier,buffer(64,4)]
    const at=Number(call('select',8,...args,buffer(4096))>>32n)
    const cap=at+'hourly subset on linux cannot select '.length
    assert.equal(call('select',8,...args,buffer(cap)),bad)
  } else if (answer[0].length===2) {
    const start=Number(names[0])/4294967296|0
    const reversed='row-002,row-001'
    const changed=s.slice(0,start)+reversed+s.slice(start+reversed.length)
    replay(['select',w,changed,p,sh,names,host,tier,[answer[0],['--only',reversed,'--tier','all'],answer[2]]])
  }
}
