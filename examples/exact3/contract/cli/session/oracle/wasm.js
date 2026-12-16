const fs = require("node:fs")
const assert = require("node:assert/strict")
const [modulePath, ...tests] = process.argv.slice(2)
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(modulePath))).exports
const result = wasm.memory.grow(3) * 65536
let value = new Uint8Array(wasm.memory.buffer)
assert.ok(tests.length)
for (const test of tests) {
  value[result] = 0
  assert.equal(wasm["laser_"+test](result), 0, test)
  // Arena allocation may grow memory and detach the previous JS view.
  value = new Uint8Array(wasm.memory.buffer)
  assert.equal(value[result], 1, test)
}
const tableArg = new DataView(wasm.memory.buffer, result + 8, 8)
tableArg.setUint32(0, result + 65536, true)
tableArg.setUint32(4, 12297, true)
value[result] = 0
assert.equal(wasm.laser_cli_production_table(result + 8, result), 0)
assert.equal(value[result], 1)
console.log((tests.length+1)+" wasm replays passed")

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
  // Capacity arithmetic precedes any read of the live ranges.
  set(state+4,0xfffffffe)
  put("","", "",7)
  set(state+4,0xfffffffd)
  put("","", "",2)
  set(state+4,0)
  set(state+16,0xffffffff)
  put("","", "!",7)
  put("","", "",2)
  set(state+16,0)
  set(rows+4,2)
  set(bytes+4,4)
  put("z/","z","end")
  set(rows+4,32)
  set(bytes+4,256)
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
  set(rows+4,8)
  set(copy+4,8)
  set(buf+4,0)
  assert.equal(wasm.laser_cli_overlay_snapshot(state,rows,bytes,copy,buf,result),4)
  set(buf+4,u32(state+16))
  for (const descriptor of [rows,copy]) {
    set(descriptor+4,7)
    assert.equal(wasm.laser_cli_overlay_snapshot(state,rows,bytes,copy,buf,result),4)
    set(descriptor+4,8)
  }
  assert.equal(wasm.laser_cli_overlay_snapshot(state,rows,bytes,copy,buf,result),0)
  assert.equal(u32(result+4),8)
  assert.deepEqual(value.slice(b+512,b+576),value.slice(b+1536,b+1600))
  assert.deepEqual(value.slice(b+1024,b+1024+u32(state+16)),value.slice(b+2048,b+2048+u32(state+16)))
  assert.equal(wasm.laser_cli_overlay_clear(state,result),0)
  assert.equal(value[result],1)
  assert.equal(u32(state+16),0)
  get("z","a",null)
  set(rows+4,32)
  put("a","a","left")
  put("b","b","right")
  get("a","a","left")
  get("b","b","right")
  console.log("overlay row replay passed")
}

// Exercise actual exported preconditions at the exact header size,
// below it and with the independent stats loan short.
{
  const base=result+4096
  const mem=new DataView(wasm.memory.buffer)
  const set=(p,n)=>mem.setUint32(p,n,true)
  function desc(at,data,n){
    set(base+at,base+data)
    set(base+at+4,n)
    return base+at
  }
  const stats=desc(0,128,7), table=desc(8,256,9), load=base+400
  const pool=desc(16,512,1), ends=desc(24,520,4), path=desc(32,544,0), src=desc(40,552,0)
  for(const call of [
    () => wasm.laser_cli_probe_cache_size(stats,table,result),
    () => wasm.laser_cli_cache_acquire(stats,table,load,pool,ends,path,src,1,result),
  ]){
    assert.equal(call(),0)
    assert.equal(mem.getUint32(result,true),0xfffffffd)
    set(stats+4,6)
    assert.equal(call(),4)
    set(stats+4,7)
    set(table+4,8)
    assert.equal(call(),4)
    set(table+4,9)
  }
  for(const n of [1,1024]) assert.equal(wasm.laser_cli_cache_transfer(n<<12,result),4)
  assert.equal(wasm.laser_cli_cache_transfer(67108864,result),4)
  assert.equal(wasm.laser_cli_cache_transfer(67108863,result),0)
}
