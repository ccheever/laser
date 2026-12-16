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
  // A bypass returning a default must be observable at every entry.
  if (name===process.argv[2]) return 0n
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
  for(let i=0;4*i+words[0]<words[1];i++){
    const base=words[0]+4*i, begin=words[base+2], count=words[base+3]
    assert.equal(call('resolved_node_bindings',plan,i),(BigInt(count)<<32n)|BigInt(begin))
    let binding=none
    for(let j=begin;j<begin+count;j++){
      const k=words[6]+4*j
      if(words[k]===0&&words[k+1]===11){binding=j;break}
    }
    assert.equal(scalar('resolved_node_id_binding',plan,i),binding)
    assert.equal(call('use_views_resolve',plan,i,none-1,slice([0,0,0],4)),0n)
  }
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
for (const line of lines('aliases')) {
  reset()
  const [words,b,id,off,n,arm,want] = line.map(x=>JSON.parse(x))
  const plan=slice(words,4), code=slice(b)
  const result=slice(new Uint32Array(4),4)
  const view=slice([0,id,1,arm,id],4)
  for (const args of [['resolved_node_argument_alias_in',plan,code,id,off,n,arm],
                      ['resolved_node_argument_alias',plan,code,view,off,n]]) {
    assert.equal(Number(call(...args,result)),want.length?4:0)
    if(want.length){
      const [start,len,offset,length]=new Uint32Array(w.memory.buffer,result+8,4)
      assert.deepEqual([offset,length,...b.slice(start,start+len)],want)
      assert.equal(call(...args,slice([0,0,0],4)),-1n)
    }
  }
  const first=words[3]
  const prop=words[first+1]
  const answer=call('resolved_node_argument',plan,code,id,prop,result)
  if(want.length) {
    assert.equal(answer,4n)
    const [start,len,offset,length]=new Uint32Array(w.memory.buffer,result+8,4)
    assert.deepEqual([offset,length,...b.slice(start,start+len)],want)
  }
  const region=words[words[1]+words[first]]
  assert.equal(scalar('resolved_node_caller_frames',plan,id,slice([region,none,region,none],4)),2)
  assert.equal(scalar('resolved_node_caller_frames',plan,id,slice([none],4)),none)
  assert.equal(scalar('resolved_node_use_source',id,id),none)
  assert.equal(scalar('resolved_node_use_source',id,id+1),id)
  assert.equal(call('use_views_resolve',plan,0,none-1,result),0n)
}
// Corrupt one row at a time, retaining all outer syntax. Each tag and
// kind refusal must be observed even with enough space to render it.
const seen=new Set()
for(const [t,a,b,e,r,c] of lines('json')){
  const rows=JSON.parse(r)
  for(let i=0;i<rows.length;i+=4){
    const key=rows[i]+'/'+rows[i+1]
    if(seen.has(key)||rows[i]===0) continue
    if([56,57,58,59].includes(rows[i])&&!rows.some((v,j)=>j%4===0&&v===71)) continue
    seen.add(key)
    for(const [j,bad] of [[i+1,999],[i,999],[i+3,12345]]){
      reset()
      const changed=rows.slice()
      changed[j]=bad
      const store=[slice(JSON.parse(b)),slice(JSON.parse(e),4),slice(changed,4),slice((c.match(/\d+/g)||[]).map(BigInt),8)]
      const n=call('authored_json',+t,+a,...store,slice(Buffer.alloc(65536)))
      // Some rows are never read (e.g. spans on state literals).
      if(n!==-2n){
        assert.ok(n>0n && rows[i]===2,key+' returned '+n)
      }
    }
  }
}
reset()
for (const len of [0,1,2,3,4,5,6,7]) {
  assert.equal(call('projection_quote',slice([1]),0,slice(Buffer.alloc(len))),-1n)
}
for (const bad of [[128],[192],[237,160,128],[240,160],[255]]) {
  assert.equal(call('projection_quote',slice(bad),0,slice(Buffer.alloc(32))),-2n)
}
for(const header of [[],Array(12).fill(0),[12,...Array(11).fill(13),0]]){
  const p=slice(header,4)
  assert.equal(scalar('use_views_new',p),0)
  assert.equal(call('use_views_nodes',p,slice([],4)),-2n)
}
for(const bad of [[],[0,none],[1,none,1,0]]) assert.equal(scalar('resolved_node_arms',slice(bad,4)),none)
const p=slice(Array(12).fill(12),4)
const view=slice([0,none,0],4)
for(const [n,h] of [[0,20],[4,6],[4,14]]) {
  const b=[0,0,0,0,0,0,0,0,0,40]
  assert.equal(call('resolved_node_literal_value',p,slice(b),view,0,b.length,
    slice(new BigUint64Array(n),8),slice(new Uint32Array(2),4),slice(Buffer.alloc(h))),-1n)
}
// A short view must be refused before its count is used as a loop bound.
reset()
const shortView=slice([0,0],4)
assert.equal(call('resolved_node_argument_alias',slice(Array(12).fill(12),4),slice([]),shortView,0,0,slice([0,0,0,0],4)),-2n)
function literal(words,code,node,off){
  reset()
  const heap=slice(Buffer.alloc(128))
  const v=call('resolved_node_literal_value',slice(words,4),slice(code),slice(node,4),off,code.length-off,
    slice(new BigUint64Array(128),8),slice(new Uint32Array(128),4),heap)
  return [...bytes(heap,Number(v>>32n),Number(v&0xffffffffn))]
}
// One boolean field, then an unknown type ID. Do not read a missing row.
const types=[...Array(11).fill(12),13,1]
assert.deepEqual(literal(types,[1,1,13,0,0,0,0,40],[0,none,0],0),[7,1,0,0,0,1,1])
assert.deepEqual(literal(types,[1,1,13,1,0,0,0,40],[0,none,0],0),[])
// Resolve two props back to back. If the second name is outside the
// string table the first result must never stand in for the second.
const [props,program,callId]=lines('aliases')[0].map(x=>JSON.parse(x))
const start=program.length
program.push(7,0,0,0,0,36,7,1,0,0,0,40)
assert.ok(literal(props,program,[0,callId,0],start).length>0)
props[props[7]+5]=none
assert.deepEqual(literal(props,program,[0,callId,0],start),[])
// Both a missing component and a missing definition arm are malformed.
for(const bad of [props[4],props[3]]){
  reset()
  const changed=props.slice()
  changed[bad]=none
  assert.equal(call('use_views_nodes',slice(changed,4),slice(new Uint32Array(1024),4)),-2n)
}
// Replay the Rust limits directly through the production ABI. Do this
// independently of the native runner and the separate Pilot fixtures.
let limits=0
for(const line of lines('limits')){
  reset()
  const [words,code,rows,off,n,alias,value]=line.map(x=>JSON.parse(x))
  const plan=slice(words,4), b=slice(code), node=slice(rows,4)
  const result=slice(new Uint32Array(4),4)
  const a=call('resolved_node_argument_alias',plan,b,node,off,n,result)
  assert.equal(a,alias.length?4n:0n,'alias limit '+limits)
  if(alias.length){
    const [start,len,offset,length]=new Uint32Array(w.memory.buffer,result+8,4)
    assert.deepEqual([offset,length,...code.slice(start,start+len)],alias)
  }
  const steps=slice(new BigUint64Array(2048),8), mem=slice(new Uint32Array(1024),4), h=slice(Buffer.alloc(8192))
  const got=call('resolved_node_literal_value',plan,b,node,off,n,steps,mem,h)
  assert.equal(Number(got>>32n),value.length,'derive limit '+limits)
  assert.deepEqual(bytes(h,value.length,Number(got&0xffffffffn)),Buffer.from(value))
  limits++
}
assert.ok(limits)
console.log(JSON.stringify({calls,limits}))
