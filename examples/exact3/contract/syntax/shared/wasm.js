const assert = require("node:assert/strict")
const fs = require("node:fs")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("tests.wasm"))).exports
const heap = api.memory.grow(1)*65536
const words = new Uint32Array(api.memory.buffer)
const at = heap/4
words[at]=heap+16
function probe(mode, count, start, lexical, pos, file, margins, edits, failed, len=9) {
  words[at+1]=len
  words.fill(233,at+4,at+13)
  assert.equal(api.laser_cs_session_probe(mode,count,start,lexical,pos,file,margins,edits,failed,heap,heap+8),0)
  return [words[at+2],...words.slice(at+4,at+13)]
}
let n=0
for (const mode of [1,2,3,4]) {
  for (const lex of [0,2]) for (const failed of [0,1]) {
    const expected=mode===4 ? (failed?11:10) : mode===3 ? 7 : lex?6:8
    const row=probe(mode,8,2,lex,6,3,1,2,failed)
    assert.deepEqual(row,[expected,17,8,mode===4&&!failed?5:6,expected,lex,
      mode<3&&!lex ? 3 : 0xffffffff,mode<3?1:0,mode===4?0:2,mode<3&&lex?1:failed])
    n++
  }
}
for (const [mode,pos,len,code] of [[0,0,9,98],[5,0,9,99],[1,9,9,98],[4,4,9,98],[4,8,9,98],[3,1,8,99]]) {
  assert.deepEqual(probe(mode,8,2,0,pos,3,1,2,0,len),[code,...Array(9).fill(233)])
  n++
}
console.log(n,"Wasm session probes matched")
for(const key of [0,1,77,0x80000000,0xfffffffe,0xffffffff]){
  assert.equal(api.laser_cs_storage_probe(key,heap+8),0)
  assert.equal(new Uint32Array(api.memory.buffer)[at+2],key===0xffffffff?0:42)
}
console.log("6 Wasm storage probes matched")
for(const [first,last] of [[0,0],[1,1],[9,27],[0x80000000,0xffffffff]]) {
  assert.equal(api.laser_cs_occurrence_probe(first,last,heap+8),0)
  assert.equal(new Uint32Array(api.memory.buffer)[at+2],42)
}
console.log("4 Wasm occurrence probes matched")
const guard=new Uint32Array(api.memory.buffer,heap,20)
guard.set([heap+16,10,0,0,17])
assert.equal(api.laser_cs_read_guard(heap,1,heap+8),0)
assert.equal(guard[2],17)
for (const id of [0,2,3]) {
  // The K requires clause refuses a bad row before arithmetic or indexing.
  assert.equal(api.laser_cs_read_guard(heap,id,heap+8),4)
  assert.equal(guard[2],17)
}
console.log("4 Wasm range precondition probes matched")
