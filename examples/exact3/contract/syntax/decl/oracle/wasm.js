const assert = require("node:assert/strict")
const fs = require("node:fs")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2] || "joined.wasm"))).exports
const heap = api.memory.grow(64)*65536
const mem = Buffer.from(api.memory.buffer)
const result = heap+64
const trace = fs.readFileSync("trace.bin")
let next = heap+256
function loan(i, bytes, words) {
  const size=typeof bytes==="number" ? bytes : bytes.length
  const p=next
  next=(next+size+7)&~7
  assert(next<=mem.length)
  if (typeof bytes==="number") mem.fill(0,p,p+size)
  else bytes.copy(mem,p)
  const addr=heap+8*i
  mem.writeUInt32LE(p,addr)
  mem.writeUInt32LE(words ? size/4 : size,addr+4)
  return addr
}
let pos=0, count=0, limits=0, resumed=0
const pending=new Map()
const hash=require("node:crypto").createHash("sha256")
function take(n) {
  const b=trace.subarray(pos,pos+n)
  assert.equal(b.length,n)
  pos+=n
  return b
}
while(pos<trace.length){
  next=heap+256
  const [op,status,value,t,n,k,a,b]=Array.from({length:8},()=>take(4).readUInt32LE())
  const tokens=take(t*4), replies=take(k*4)
  const tok=loan(0,tokens,true)
  const rep=loan(1,replies,true)
  const rows=take(a*4)
  const bytes=take(n), text=loan(2,bytes,false)
  const message=take(b)
  const output=loan(3,(a+512)*4,true)
  const diag=loan(4,Math.max(1,b),false)
  assert.equal(api[process.argv[3] || "laser_cs_decl_parse"](op,tok,text,rep,output,diag,result),0)
  assert.equal(mem.readUInt32LE(result),status,`call ${count} op ${op}`)
  assert.equal(mem.readUInt32LE(result+4),value)
  for(const [ptr,expected] of [[output,rows],[diag,message]]){
    const from=mem.readUInt32LE(ptr)
    assert(mem.subarray(from,from+expected.length).equals(expected),`call ${count} op ${op} bytes`)
  }
  // Reuse the previous suspension for this exact suffix and reply chain.
  // Interleaved nested requests can use different operations and suffixes.
  if (!process.argv[3] && api.laser_cs_decl_step) {
    const key=op+":"+t+":"+tokens.toString("base64")+":"+bytes.toString("base64")
    const prev=pending.get(key)
    const from=mem.readUInt32LE(output)
    mem.fill(0,from,from+(a+512)*4)
    const state=loan(5,128,true)
    const saved=mem.readUInt32LE(state)
    if(prev && replies.length>=prev.replies.length+16 &&
       replies.subarray(0,prev.replies.length).equals(prev.replies)){
      prev.rows.copy(mem,from)
      prev.state.copy(mem,saved)
      if(prev.state.readUInt32LE()!==0)resumed++
    }
    mem.fill(0,mem.readUInt32LE(diag),mem.readUInt32LE(diag)+b)
    assert.equal(api.laser_cs_decl_step(op,tok,text,rep,output,diag,state,result),0)
    assert.equal(mem.readUInt32LE(result),status,`resume ${count} op ${op}`)
    assert.equal(mem.readUInt32LE(result+4),value)
    for(const [ptr,expected] of [[output,rows],[diag,message]]){
      const start=mem.readUInt32LE(ptr)
      assert(mem.subarray(start,start+expected.length).equals(expected),`resume ${count} op ${op} bytes`)
    }
    if(status===402)pending.set(key,{rows,replies,state:Buffer.from(mem.subarray(saved,saved+128))})
    else pending.delete(key)
  }
  // Exhaust every prefix of the published row arena. These calls
  // also cover temporary rows which become links in later passes.
  if(process.env.DECL_LIMITS){
    const from=mem.readUInt32LE(output)
    for(let cap=11;cap<a;cap++){
      mem.fill(0,from,from+4*a)
      mem.writeUInt32LE(cap,output+4)
      assert.equal(api[process.argv[3] || "laser_cs_decl_parse"](op,tok,text,rep,output,diag,result),0)
      assert.equal(mem.readUInt32LE(result),3,`row limit ${cap}, call ${count}, op ${op}`)
      hash.update(mem.subarray(from,from+4*cap))
      limits++
    }
    mem.writeUInt32LE(a+512,output+4)
    if(b>0){
      mem.writeUInt32LE(b-1,diag+4)
      assert.equal(api[process.argv[3] || "laser_cs_decl_parse"](op,tok,text,rep,output,diag,result),0)
      assert.equal(mem.readUInt32LE(result),6,`text limit, call ${count}`)
      limits++
    }
  }
  count++
}
const clauses=fs.readFileSync("clauses.bin")
for(let i=0;i<clauses.length;i+=5){
  next=heap+256
  const tokens=Buffer.alloc(44*4)
  for(let j=0;j<3;j++){
    const kind=clauses[i+j]
    tokens.writeUInt32LE(kind===1?0:kind,44*j)
    tokens.writeUInt32LE(kind===1?1:0,44*j+24)
    tokens.writeUInt32LE(kind===1?2:1,44*j+28)
  }
  tokens.writeUInt32LE(9,132)
  const tok=loan(0,tokens,true), text=loan(1,Buffer.from("ab")), word=loan(2,Buffer.from("a"))
  assert.equal(api.laser_cs_decl_clause(tok,text,word,clauses[i+3],result),0)
  assert.equal(mem.readUInt32LE(result),clauses[i+4])
}
if(!process.argv[3] && api.laser_cs_decl_step) {
  // A checkpoint is a loan from the previous request. Reject a short
  // state and mismatched row, reply and token bounds before restoration.
  const check=(length,idx,value,status,unused=0)=>{
    next=heap+256
    const eof=Buffer.alloc(44)
    eof.writeUInt32LE(9)
    const tok=loan(0,eof,true), text=loan(1,unused,false), rep=loan(2,0,true)
    const output=loan(3,64,true), diag=loan(4,1,false)
    const words=Buffer.alloc(length*4)
    if(idx!==null){
      words.writeUInt32LE(12)
      words.writeUInt32LE(13,16)
      words.writeUInt32LE(value,idx*4)
    }
    const state=loan(5,words,true)
    if(unused){
      assert.equal(api.laser_cs_decl_parse(71,tok,text,rep,output,diag,result),0)
      assert.equal(mem.readUInt32LE(result),1)
    }
    assert.equal(api.laser_cs_decl_step(unused?71:300,tok,text,rep,output,diag,state,result),0)
    assert.equal(mem.readUInt32LE(result),status)
  }
  // A view lookup splits the text loan into node name and diagnostic.
  for(const [off,mid,status] of [[0,0,0],[1,1,0],[1,0,403],[0,2,403]]){
    next=heap+256
    const eof=Buffer.alloc(44), args=Buffer.alloc(24)
    eof.writeUInt32LE(9)
    args.writeUInt32LE(off,12)
    args.writeUInt32LE(mid,16)
    const tok=loan(0,eof,true), text=loan(1,Buffer.from("x"),false)
    const rep=loan(2,args,true), output=loan(3,96,true), diag=loan(4,1,false)
    assert.equal(api.laser_cs_decl_parse(302,tok,text,rep,output,diag,result),0)
    assert.equal(mem.readUInt32LE(result),status)
  }
  check(31,null,0,3)
  check(32,null,0,0)
  // No token references text in this EOF-only probe. A sentinel outside
  // all spellings detects accidental full-document validation per step.
  check(32,null,0,404,Buffer.from([255]))
  for(const [idx,value] of [[4,17],[6,1],[3,1],[0,13]])check(32,idx,value,403)
}
if(!process.argv[3] && !process.argv[2])assert(resumed>0)
console.log("Resumed",resumed,"checkpointed calls")
console.log("Wasm matched",count,"calls and",clauses.length/5,"windows")

if(process.env.DECL_LIMITS){
  const digest=hash.digest("hex")
  console.log("Capacity checks",limits,digest)
  if(process.env.DECL_LIMITS!=="measure")
    assert.equal(digest,fs.readFileSync(process.env.DECL_LIMITS,"utf8").trim())
}
