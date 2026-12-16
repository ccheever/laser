// Fixed Rust answers, with environment ordering normalized only in the oracle.
function canonicalProducts(input,runs) {
  const pieces=[]
  let i=0
  function frame() {
    const start=i
    i+=4+input.readUInt32LE(start)
    assert(i<=input.length)
    return input.subarray(start,i)
  }
  for(let r=0;r<runs;r++){
    pieces.push(frame(),frame(),frame())
    const pairs=[]
    for(;;){
      const k=frame()
      if(k.length===4) break
      pairs.push([k,frame()])
    }
    pairs.sort(([a],[b])=>Buffer.compare(a.subarray(4),b.subarray(4)))
    pieces.push(...pairs.flat(),Buffer.alloc(4))
  }
  return Buffer.concat([...pieces,input.subarray(i)])
}
function productsProbe(){
  const vectors=fs.readFileSync('oracle/products.jsonl','utf8').trim().split('\n')
  let checked=0
  for(const line of vectors){
    const [input,all,status,error,doc,events,run,only,code,stats,gold]=JSON.parse(line)
    at=base
    const meta=slice(Buffer.from(input)),tmp=slice(Buffer.alloc(8192)),ret=alloc(8)
    assert.equal(api.laser_lo_artifacts_metadata(meta,text(''),text(''),+all,tmp,ret),0)
    assert.equal(bytes().readBigUInt64LE(ret),BigInt(status))
    if(error){
      const n=call('diagnostic',meta,BigInt(status),tmp)
      assert.equal(read(tmp,n),error)
    }
    const target=text(doc),log=text(events),data=slice(Buffer.alloc(8192))
    const layout=slice({length:3},4),out=slice(Buffer.alloc(8192))
    const products=(a=tmp,b=data,c=out,d=layout)=>call('products',target,log,+run,+only,a,b,c,d)
    assert.equal(products(),code)
    if(!code){
      assert.deepEqual([0,4,8].map(i=>bytes().readUInt32LE(ptr(layout)+i)),stats)
      const actual=Buffer.from(bytes().subarray(ptr(out),ptr(out)+stats[2]))
      assert.deepEqual(canonicalProducts(actual,stats[0]),Buffer.from(gold))
      const small=slice(Buffer.alloc(stats[2]-1))
      assert.equal(products(tmp,data,small),0xffffffff)
      assert.equal(products(tmp,data,slice(Buffer.alloc(stats[2]))),0)
      assert.equal(products(tmp,data,out,slice({length:2},4)),0xffffffff)
      assert.equal(products(text('')),0xffffffff)
      assert.equal(products(tmp,text('')),0xffffffff)
    }
    checked++
  }
  console.log('Product vectors',checked)
}
productsProbe()
