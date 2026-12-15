const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([id,info,readings,keys,[np,ne],text,expected,error]) {
  const ib=Buffer.from(id), tb=Buffer.from(text), answer=Buffer.from(error||'')
  const room=ptr+1024+ib.length+answer.length+tb.length+keys.length*16-api.memory.buffer.byteLength
  if (room>0) api.memory.grow(Math.ceil(room/65536))
  const b=Buffer.from(api.memory.buffer)
  let cursor=ptr+8
  function input(xs,word=false) {
    const p=cursor
    b.writeUInt32LE(p+8,p)
    b.writeUInt32LE(xs.length,p+4)
    if (word) xs.forEach((v,i)=>b.writeBigUInt64LE(BigInt(v),p+8+8*i))
    else Buffer.from(xs).copy(b,p+8)
    cursor+=8+(word ? 8*xs.length : 8*Math.ceil(xs.length/8))
    return p
  }
  const flags=input(info,true), prices=input(readings,true), words=input(keys.slice(0,6),true)
  const paths=input(keys.slice(6,6+np),true)
  const exclusive=input(keys.slice(6+np,6+np+ne),true), requires=input(keys.slice(6+np+ne),true)
  const bytes=input(tb), ident=input(ib), ends=input(Buffer.alloc(np*4+4,33)), bad=input([0xff])
  const span=cursor, dst=cursor+8
  function key(i) {
    const word=BigInt(keys[i+6])
    const offset=Number(word>>32n), n=Number(word&0xffffffffn)
    return [offset,n]
  }
  function call(n) {
    b.writeUInt32LE(n,ends+4)
    assert.equal(api.laser_lo_units_definition(flags,prices,words,paths,exclusive,requires,bytes,ends,ptr),0)
    return b.readBigUInt64LE(ptr)
  }
  // Short info or words are refused before any check.
  b.writeUInt32LE(info.length-1,flags+4)
  assert.equal(call(np),0xffffffffffffffffn)
  b.writeUInt32LE(info.length,flags+4)
  b.writeUInt32LE(5,words+4)
  assert.equal(call(np),0xffffffffffffffffn)
  b.writeUInt32LE(6,words+4)
  if(np) {
    assert.equal(call(np-1),0xffffffffffffffffn)
    assert(b.subarray(ends+8,ends+8+np*4+4).every(x=>x===33))
  }
  const value=call(np)
  assert.equal(b.readUInt32LE(ends+8+4*np),0x21212121)
  const kind=Number(value&0xffffffffn)
  if(error===null){
    assert.equal(value,0n)
    assert.equal(expected.length,np)
    for(let i=0;i<np;i++){
      const n=b.readUInt32LE(ends+8+4*i)
      const [off,len]=key(i)
      assert(n<=len)
      assert.deepEqual(tb.subarray(off,off+n),Buffer.from(expected[i]))
    }
  }else{
    assert(kind>=1&&kind<=22)
    const index=Number(value>>32n)
    assert.equal(index!==0,kind===2)
    const [offset,length]=index?key(index-1):[0,0]
    b.writeUInt32LE(bytes+8+offset,span)
    b.writeUInt32LE(length,span+4)
    b.writeUInt32LE(dst+8,dst)
    const message=n=>{
      b.writeUInt32LE(n,dst+4)
      assert.equal(api.laser_lo_units_definition_message(kind,ident,span,dst,ptr),0)
      assert.equal(b.readBigUInt64LE(ptr),BigInt(answer.length))
    }
    b.fill(33,dst+8,dst+8+answer.length+1)
    message(answer.length-1)
    assert(b.subarray(dst+8,dst+8+answer.length+1).every(x=>x===33))
    message(answer.length)
    assert.deepEqual(b.subarray(dst+8,dst+8+answer.length),answer)
    assert.equal(b[dst+8+answer.length],33)
    // Codes outside 1..22 have no message. A path that is not UTF-8 has no
    // Rust spelling and is refused.
    for(const other of [0,23]) {
      b.writeUInt32LE(answer.length,dst+4)
      assert.equal(api.laser_lo_units_definition_message(other,ident,span,dst,ptr),0)
      assert.equal(b.readBigUInt64LE(ptr),0n)
    }
    if(kind===2) {
      b.writeUInt32LE(b.readUInt32LE(bad),span)
      b.writeUInt32LE(1,span+4)
      b.writeUInt32LE(dst+8,dst)
      b.writeUInt32LE(answer.length+64,dst+4)
      assert.equal(api.laser_lo_units_definition_message(2,ident,span,dst,ptr),0)
      assert.equal(b.readBigUInt64LE(ptr),0xffffffffffffffffn)
    }
  }
}
let count=0
for(const file of process.argv.slice(3)) {
  for(const line of fs.readFileSync(file,'utf8').split('\n').filter(Boolean)) {
    const row=JSON.parse(line,(k,v,ctx)=>typeof v==='number'&&!Number.isSafeInteger(v) ? BigInt(ctx.source) : v)
    check(row)
    // The same row with every text span moved three bytes later.
    const [id,info,readings,keys,counts,text,expected,error]=row
    const moved=keys.map(k=>BigInt(k)===0xffffffffffffffffn ? BigInt(k) : BigInt(k)+(3n<<32n))
    check([id,info,readings,moved,counts,'xyz'+text,expected,error])
    count++
  }
}
assert(count>0)
console.log(count)
