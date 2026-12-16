const records=fs.readFileSync("oracle/environment.jsonl","utf8").trim().split("\n")
for(const row of records){
  at=base
  const [src,words,groups,priv,want]=JSON.parse(row)
  const input=text(src),fields=slice(words,8),dst=slice(Buffer.alloc(2048))
  function run(d=dst,w=fields) {return call('environment',input,w,+groups,+priv,d)}
  const n=run()
  assert(n<2048)
  const got={}
  let i=ptr(dst)
  function size(){i+=4;return bytes().readUInt32LE(i-4)}
  while(i<ptr(dst)+n){
    const k=size(),key=bytes().toString('utf8',i,i+k)
    i+=k
    const v=size()
    if(v===0xffffffff)got[key]=null
    else{got[key]=Array.from(bytes().subarray(i,i+v));i+=v}
  }
  assert.equal(i,ptr(dst)+n)
  assert.deepEqual(got,want)
  for(const len of [0,1,3,4,29,31,32,33,34,128,255,480,n-1,n]){
    assert.equal(run(slice(Buffer.alloc(len))),len===n?n:0xffffffff)
  }
  assert.equal(run(dst,slice(words.slice(1),8)),0xfffffffe)
  for(const j of [0,1,2,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18]){
    const bad=words.slice()
    bad[j]=0xfffffffe
    assert.equal(run(dst,slice(bad,8)),0xfffffffe)
  }
  for(const j of [12,14]){
    for(const k of [1,2,3,4]){
      const bad=words.slice()
      bad[j]=k
      assert.equal(run(dst,slice(bad,8)),0xfffffffe)
    }
  }
}
console.log('Environment vectors',records.length)
