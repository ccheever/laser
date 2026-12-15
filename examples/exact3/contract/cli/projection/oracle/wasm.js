// The wasm ABI passes slice descriptors by address. Grow once and reset
// the scratch cursor between calls. Keep raw floating cells as BigInt.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync('projection.wasm'))
const w = new WebAssembly.Instance(mod).exports
const base = w.memory.grow(32) * 65536
const none = 0xffffffff
let cursor, calls = 0
function reset() {cursor = base + 8}
function slice(values, width = 1) {
  const ptr = cursor
  const view = new DataView(w.memory.buffer)
  view.setUint32(ptr, ptr+8, true)
  view.setUint32(ptr+4, values.length, true)
  const array = width === 1 ? Uint8Array : width === 4 ? Uint32Array : BigUint64Array
  new array(w.memory.buffer, ptr+8, values.length).set(values)
  cursor += 8 + Math.ceil(width * values.length / 8)*8
  return ptr
}
function call(name, ...args) {
  ++calls
  new DataView(w.memory.buffer).setBigInt64(base, -1234n, true)
  assert.equal(w['laser_cli_'+name](...args, base), 0, name)
  return new DataView(w.memory.buffer).getBigInt64(base, true)
}
function scalar(name,...args) {return Number(BigInt.asUintN(32,call(name,...args)))}
function bytes(ptr, len, offset = 0) {return Buffer.from(w.memory.buffer, ptr+8+offset, len)}
function lines(name) {return fs.readFileSync(name+'.tsv','utf8').trimEnd().split('\n').map(x=>x.split('\t'))}

for (const [a,b] of lines('quote')) {
  reset()
  const text = slice(Buffer.from(a,'hex'))
  const want = Buffer.from(b,'hex')
  const dst = slice(Buffer.alloc(want.length))
  assert.equal(Number(call('projection_quote',text,0,dst)),want.length)
  assert.deepEqual(bytes(dst,want.length),want)
  assert.equal(call('projection_quote',text,0,slice(Buffer.alloc(want.length-1))),-1n)
}
for (const [t,a,b,e,r,c,plain,full] of lines('json')) {
  reset()
  const store = [slice(JSON.parse(b)),slice(JSON.parse(e),4),slice(JSON.parse(r),4),slice((c.match(/\d+/g)||[]).map(BigInt),8)]
  for (const [name,ids,want] of [['tests_json',[+t],plain],['authored_json',[+t,+a],full]]) {
    const n = Buffer.byteLength(want)
    const dst = slice(Buffer.alloc(n))
    assert.equal(Number(call(name,...ids,...store,dst)),n)
    assert.deepEqual(bytes(dst,n),Buffer.from(want))
    assert.equal(call(name,...ids,...store,slice(Buffer.alloc(n-1))),-1n)
  }
}
for (const line of lines('plans')) {
  reset()
  const [words,code,rows,values] = line.map(x=>JSON.parse(x))
  const plan=slice(words,4), b=slice(code)
  assert.equal(scalar('use_views_new',plan),1)
  const output=slice(new Uint32Array(rows.length),4)
  assert.equal(Number(call('use_views_nodes',plan,output)),rows.length)
  assert.deepEqual(bytes(output,rows.length*4),Buffer.from(Uint32Array.from(rows).buffer))
  if(rows.length) assert.equal(call('use_views_nodes',plan,slice(new Uint32Array(rows.length-1),4)),-1n)
  const steps=slice(new BigUint64Array(2048),8), mem=slice(new Uint32Array(1024),4), h=slice(Buffer.alloc(8192))
  for(let i=0;i<values.length;) {
    const [start,off,n,len]=values.slice(i,i+4)
    i+=4
    const node=rows.slice(start,start+3+2*rows[start+2])
    const view=slice(node,4)
    const args=off===none ? ['resolved_node_test_id',plan,b,view] : ['resolved_node_literal_value',plan,b,view,off,n]
    const v=call(...args,steps,mem,h)
    assert.equal(Number(v>>32n),len)
    assert.deepEqual(bytes(h,len,Number(v&0xffffffffn)),Buffer.from(values.slice(i,i+len)))
    i+=len
    if(off!==none) continue
    assert.equal(scalar('resolved_node_arms',view),node[2])
    const dst=slice(new Uint32Array(node.length),4)
    assert.equal(Number(call('use_views_resolve',plan,node[0],node[1],dst)),node.length)
    assert.deepEqual(bytes(dst,node.length*4),Buffer.from(Uint32Array.from(node).buffer))
  }
}
console.log(JSON.stringify({calls}))
