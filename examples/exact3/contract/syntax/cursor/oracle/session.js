// Re-run the parser session and its typed arenas in the exported module.
// Reacquire views after calls since growing an arena may move memory.
const fs = require("node:fs")
const assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2] || "syntax.wasm"))).exports
const heap = api.memory.grow(2)*65536
function words(offset,n) {return new Uint32Array(api.memory.buffer,heap+offset,n)}
function slice(i,offset,count) {
  words(i*8,2).set([heap+offset,count])
  return heap+i*8
}
function input(i,offset,str) {
  const b=Buffer.from(str)
  new Uint8Array(api.memory.buffer,heap+offset,b.length).set(b)
  return slice(i,offset,b.length)
}
const out=heap+64
const state=slice(0,200,9)
let count=0
for(const mode of [1,2,3,4]) {
  for(const n of [0,5]) for(const bad of [0,1]) {
    const status=mode<=2 ? api.laser_cs_p_file_request(2-mode,17,8,n,state,out)
      : api.laser_cs_p_session_open(mode,17,8,2,n,state,out)
    assert.equal(status,0)
    assert.equal(words(64,1)[0],mode)
    assert.equal(api.laser_cs_p_session_finish(mode,6,9,3,4,bad,state,out),0)
    const phase=mode===4 ? (bad?11:10) : mode===3 ? 7 : n?6:8
    assert.deepEqual([...words(200,9)],[17,8,phase===10?5:6,phase,n,
      mode<=2&&!n?9:0xffffffff,mode<=2?3:0,mode===4?0:4,mode<=2&&n?1:bad])
    assert.equal(words(64,1)[0],phase)
    count++
  }
}
for(const [id,answer] of [["list-type",1],["method-form",1],["view-keyword",1],
    ["else-keyword",1],["match-default",1],["match-defaults",0],["list",0]]) {
  assert.equal(api.laser_cs_p_retired_id(input(1,512,"syntax-"+id),out),0)
  assert.equal(new Uint8Array(api.memory.buffer,out,1)[0],answer)
  count++
}
const src=input(1,512,"é\r\nabcd")
const text=input(2,700,"x12")
words(1024,15).set([2,2,2,4,1,2,1,2,1,1,2,1,2,1,1])
for(const capacity of [8,9,10]) {
  assert.equal(api.laser_cs_p_apply_optional(src,slice(3,1024,15),text,slice(4,2048,capacity),out),0)
  assert.equal(words(64,1)[0],capacity<9?0xffffffff:9)
  if(capacity>=9) assert.equal(Buffer.from(api.memory.buffer,heap+2048,9).toString(),"é\r\n12axd")
  count++
}
const sample=input(1,512,"abc\r\ndef")
words(1024,40).set([7,3,5,12,1,2,3,99,1,4, 6,3,5,12,1,2,3,99,1,4,
                   7,3,5,12,1,2,3,99,2,4, 7,3,5,12,0,2,3,99,1,4])
for(const [lines,bytes,code] of [[3,10,3],[4,9,6],[4,10,0]]) {
  assert.equal(api.laser_cs_p_margin_map(sample,slice(3,1024,40),slice(4,1800,lines),
    slice(5,1900,20),slice(6,2048,bytes),out),0)
  assert.equal(words(64,1)[0],code)
  if(code===0) {
    assert.equal(words(64,2)[1],2)
    assert.deepEqual([...words(1900,10)],[1,1,4,2,4,0,2,4,4,10])
    assert.equal(Buffer.from(api.memory.buffer,heap+2048,10).toString(),"bcbcbc\ndef")
  }
  count++
}
console.log(count,"Wasm parser session cases matched")
const history=words(1024,40)
history.set([4,6,7,12,0,1,1,1,1,1, 4,5,7,12,1,1,1,1,1,1,
             4,6,7,13,2,1,1,1,1,1, 4,6,7,12,3,1,1,1,1,1])
let queries=0
for(const [size,key,n] of [[6,0,3],[5,0,0xffffffff],[1,5,1]]) {
  words(800,5).set([4,6,7,12,0])
  assert.equal(api.laser_cs_p_span_map(slice(0,1024,40),slice(1,800,key),slice(2,1200,size),out),0)
  assert.equal(words(64,1)[0],n)
  if(n===3) assert.deepEqual([...words(1200,6)],[1,1,0,3,2,2])
  if(n===1) assert.equal(words(1200,1)[0],3)
  queries++
}
for(const [used,id,next,length] of [[0,0,1,1],[1,1,1,1],[1,2,0,1]]) {
  assert.equal(api.laser_cs_p_store_extent(used,id,slice(1,1024,10),slice(2,1200,20),out),0)
  assert.deepEqual([...words(64,2)],[next,length])
  assert.deepEqual([...words(1200,10)],[...words(1024,10)])
  queries++
}
for (const keep of [0,1]) {
  assert.equal(api.laser_cs_p_extent_close(2,1,keep,out),0)
  assert.equal(words(64,1)[0],1+keep)
  queries++
}
console.log(queries,"Wasm span and extent cases matched")
