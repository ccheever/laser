const fs = require("node:fs")
const assert = require("node:assert/strict")
const [modulePath, ...tests] = process.argv.slice(2)
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(modulePath))).exports
const result = wasm.memory.grow(1) * 65536
const value = new Uint8Array(wasm.memory.buffer)
assert.ok(tests.length)
for (const test of tests) {
  value[result] = 0
  assert.equal(wasm["laser_"+test](result), 0, test)
  assert.equal(value[result], 1, test)
}
console.log(tests.length+" wasm replays passed")

// Wasm represents each by-value slice argument with a descriptor in
// linear memory. All loan areas below are disjoint in the fresh page.
assert.ok(wasm.laser_cli_overlay_put)
{
  const b = result + 64
  const mem = new DataView(wasm.memory.buffer)
  const u32 = p => mem.getUint32(p,true)
  const set = (p,n) => mem.setUint32(p,n,true)
  function span(pos, offset, length) {
    set(b+pos,b+offset)
    set(b+pos+4,length)
    return b+pos
  }
  const state=b, rows=span(32,512,32), bytes=span(40,1024,256)
  function src(pos,offset,s) {
    const data=typeof s === "string" ? Buffer.from(s) : s
    value.set(data,b+offset)
    return span(pos,offset,data.length)
  }
  function put(raw,key,text,expected=0) {
    assert.equal(wasm.laser_cli_overlay_put(state,rows,bytes,src(48,128,raw),src(56,192,key),src(64,256,text),result),0)
    assert.equal(u32(result),expected)
  }
  function get(raw,key,expected) {
    assert.equal(wasm.laser_cli_overlay_get(state,rows,bytes,src(48,128,raw),src(56,192,key),result),0)
    const start=u32(result), end=u32(result+4)
    assert.equal(start===0xffffffff ? null : Buffer.from(value.slice(b+1024+start,b+1024+end)).toString(),expected)
  }
  put("z","z","end")
  put("c","a","both")
  put("b","b","middle")
  get("z","a","both")
  get("z","unknown","end")
  get("unknown","unknown",null)
  put("a","a/","first updated")
  put("b","b","")
  get("c","a","first updated")
  get("c","c","both")
  get("b","b","")
  get("z","z","end")
  assert.equal(u32(state+4),8)
  assert.equal(Buffer.from(value.slice(b+1024,b+1024+u32(state+16))).toString(),"afirst updatedbcbothzend")
  put("x","y",Uint8Array.of(255),3)
  set(rows+4,8)
  put("z","new","later",2)
  get("z","z","end")
  set(rows+4,32)
  set(bytes+4,u32(state+16))
  put("z","new","later",2)
  set(bytes+4,256)
  const copy=span(72,1536,32), buf=span(80,2048,256)
  assert.equal(wasm.laser_cli_overlay_snapshot(state,rows,bytes,copy,buf,result),0)
  assert.equal(u32(result+4),8)
  assert.deepEqual(value.slice(b+512,b+576),value.slice(b+1536,b+1600))
  assert.deepEqual(value.slice(b+1024,b+1024+u32(state+16)),value.slice(b+2048,b+2048+u32(state+16)))
  assert.equal(wasm.laser_cli_overlay_clear(state,result),0)
  assert.equal(value[result],1)
  assert.equal(u32(state+16),0)
  get("z","a",null)
  console.log("overlay row replay passed")
}
