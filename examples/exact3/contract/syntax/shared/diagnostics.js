const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("diagnostics_tests.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const ptr = api.memory.grow(1)*65536
for(let i=0;i<13;i++) {
  assert.equal(api.laser_cs_probe_error(i,ptr),0)
  assert.equal(new Uint32Array(api.memory.buffer,ptr,1)[0],42)
}
console.log("13 Wasm diagnostic loans matched")

// Use the same Rust statement capture as the graph differential.
// The cursor check compares the archive to a fresh Rust capture.
const fs=require("node:fs"),path=require("node:path")
const source=fs.readFileSync(path.join(__dirname,"../oracle/vectors/repairs.lsrk.gz"))
const line=require("node:zlib").gunzipSync(source).toString().split("\n")
  .find(x=>x.startsWith("const CS_CURSOR_STATEMENTS: "))
const capture=Buffer.from(line.split('"')[1].replaceAll("\\x",""),"hex")
let offset=0,seen=0
function word() {
  const x=capture.readUInt32LE(offset)
  offset+=4
  return x
}
function take() {
  const n=word()
  offset+=n
  return capture.subarray(offset-n,offset)
}
const heap=api.memory.grow(1)*65536
function loan(slot,start,len) {
  new Uint32Array(api.memory.buffer,heap+8*slot,2).set([heap+start,len])
  return heap+8*slot
}
while(offset<capture.length) {
  take()
  word()
  word()
  const code=take()
  if(!code.length) word()
  const message=take(),site=[word(),word(),word(),word(),0]
  if(!code.length) continue
  const size=code.length+message.length
  assert(size<=2048)
  const input=Buffer.from(api.memory.buffer)
  input.set(code,heap+128)
  input.set(message,heap+128+code.length)
  new Uint32Array(api.memory.buffer,heap+64,5).set(site)
  const result=api.laser_cs_probe_refusal(loan(0,128,code.length),loan(1,128+code.length,message.length),
    loan(2,64,5),loan(3,4096,size),heap+32)
  assert.equal(result,0)
  const output=Buffer.from(api.memory.buffer)
  assert.equal(output.readUInt32LE(heap+32),code.length)
  assert.deepEqual(output.subarray(heap+4096,heap+4096+size),Buffer.concat([code,message]))
  assert.deepEqual([...new Uint32Array(api.memory.buffer,heap+64,5)],site)
  seen++
}
assert.equal(offset,capture.length)
assert.equal(seen,69)
console.log(seen,"Wasm statement refusals matched")
