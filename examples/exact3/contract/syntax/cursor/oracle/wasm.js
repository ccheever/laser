const assert = require("node:assert/strict")
const fs = require("node:fs")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("syntax.wasm"))).exports
const heap = api.memory.grow(6) * 65536
const mem = Buffer.from(api.memory.buffer)
const words = new Uint32Array(api.memory.buffer, heap, 40)
function pair(i, ptr, length) {
  words[2*i] = ptr
  words[2*i+1] = length
  return heap+8*i
}
const input = fs.readFileSync("trees.bin")
const source = heap+256, raw = source+4096, stack = raw+32768
const leaves = stack+32768, events = leaves+32768, order = events+32768
const nodes = order+65536, addr = nodes+65536, out = heap+96
let pos=0, trees=0, checked=0
function next() {
  const x = input.readUInt32LE(pos)
  pos+=4
  return x
}
while (pos<input.length) {
  const width=next(), end=pos+width
  const size=next(), n=next(), e=next(), count=next()
  assert(size<=4096 && n*5<=8192 && e*4<=8192 && count*9<=16384)
  mem.set(input.subarray(pos,pos+size),source)
  pos+=size
  mem.set(input.subarray(pos,pos+e*16),events)
  pos+=e*16
  const s=pair(0,source,size), r=pair(1,raw,5*n), tmp=pair(2,stack,8192)
  assert.equal(api.laser_cs_scan_raw(s,r,tmp,out),0)
  assert.equal(words[24],0)
  assert.equal(words[26],n)
  assert.equal(api.laser_cs_lex_cst(s,pair(3,leaves,5*n),tmp,out),0)
  assert.equal(words[24],0)
  assert.equal(words[26],n)
  assert(mem.subarray(leaves,leaves+20*n).equals(input.subarray(pos,pos+20*n)))
  pos+=20*n
  const rows=pair(5,nodes,count*9)
  assert.equal(api.laser_cs_build_cst(s,r,pair(3,events,e*4),tmp,pair(4,order,16384),rows,out),0)
  assert.equal(words[24],0)
  assert.equal(words[25],count)
  for(let id=0;id<count;id++) {
    const row=new Uint32Array(api.memory.buffer,nodes+36*id,9)
    assert.deepEqual([row[0],row[3],row[4],row[5],row[7]-id,row[2]-row[1]],
      [next(),next(),next(),next(),next(),next()])
    next() // Balance and node_at are checked directly by laser test.
    const len=next()
    assert(len<=4096)
    assert.equal(api.laser_cs_cst_address(rows,id,pair(6,addr,len),out),0)
    assert.equal(words[24],len)
    assert(mem.subarray(addr,addr+len).equals(input.subarray(pos,pos+len)))
    pos+=len
    checked++
  }
  for(let i=0;i<4;i++){next();const len=next();pos+=len}
  const length=next()
  assert(length<=4096)
  mem.set(input.subarray(pos,pos+length),addr)
  pos+=length
  const slip=next(), expected=next()
  assert.equal(api.laser_cs_wrap_diff_lines(s,pair(6,addr,length),out),0)
  assert.equal(words[24],expected)
  const silent=next(), exact=next()
  assert.equal(silent,slip)
  assert.equal(api.laser_cs_measure_edit_geometry(s,pair(6,addr,length),rows,slip,out),0)
  assert.equal(words[24],expected)
  assert.equal(mem[out+4],silent)
  assert.equal(mem[out+5],exact)
  assert.equal(pos,end)
  trees++
}
console.log(trees,"Wasm trees,",checked,"nodes matched")
console.log(trees,"Wasm geometry reports matched")

// The lexer prefix and parser suffix refer to immutable records.
// Verify the full stable permutation and its published length.
const errors = fs.readFileSync("errors.bin")
let offset=0, merged=0
while (offset<errors.length) {
  const lexed=errors.readUInt32LE(offset)
  const size=errors.readUInt32LE(offset+4)
  const count=errors.readUInt32LE(offset+8)
  assert(size<=128 && count<=size)
  offset+=12
  mem.set(errors.subarray(offset,offset+size*12),raw)
  offset+=size*12
  assert.equal(api.laser_cs_p_merge_refusals(lexed,pair(0,raw,3*size),pair(1,order,size),out),0)
  assert.equal(words[24],0)
  assert.equal(words[25],count)
  assert(mem.subarray(order,order+count*4).equals(errors.subarray(offset,offset+count*4)))
  offset+=count*4
  merged++
}
assert.equal(offset,errors.length)
console.log(merged,"Wasm diagnostic streams matched")

const closing=fs.readFileSync("closing.bin")
let closed=0
offset=0
while (offset<closing.length) {
  const size=closing.readUInt32LE(offset)
  const count=closing.readUInt32LE(offset+4)
  assert(size<=128 && count<=size)
  offset+=8
  mem.set(closing.subarray(offset,offset+size*12),raw)
  offset+=size*12
  assert.equal(api.laser_cs_p_file_refusals(pair(0,raw,3*size),pair(1,order,size),out),0)
  assert.equal(words[24],0)
  assert.equal(words[25],count)
  assert(mem.subarray(order,order+count*4).equals(closing.subarray(offset,offset+count*4)))
  offset+=count*4
  closed++
}
assert.equal(offset,closing.length)
console.log(closed,"Wasm file close streams matched")

// Exercise the same four-row window that the native parser lends.
const views = fs.readFileSync("nodes.bin")
let cursor=0, dispatched=0
function word() {
  const value=views.readUInt32LE(cursor)
  cursor+=4
  return value
}
function bytes() {
  const n=word()
  cursor+=n
  return views.subarray(cursor-n,cursor)
}
const reasons=[
  "syntax-view-depth","syntax-state","syntax-expected-node","syntax-continuation-indent",
  "syntax-provide-in-view","syntax-stray-keyword","syntax-map-view","syntax-map-view",
  "syntax-expected-newline"
]
while(cursor<views.length) {
  const src=bytes(), depth=word()
  word() // at_continuation has its own comparison in the K replay.
  const request=word()
  assert(src.length<=4096)
  mem.set(src,source)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,79,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,events,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  assert.equal(words[28],0)
  const size=Math.min(words[27],4)*11, length=words[29]
  assert.equal(api.laser_cs_p_node(depth,pair(0,leaves,size),pair(1,order,length),pair(2,addr,4096),out),0)
  const command=words[24], value=words[25]
  if(request) {
    assert.equal(command,request)
    assert.equal(value,request===3?word():depth+1)
  } else {
    const at=command===28?1:0
    assert.equal(word(),at)
    assert.equal(bytes().toString(),reasons[command-20])
    for(let i=1;i<=4;i++) assert.equal(mem.readUInt32LE(leaves+44*at+4*i),word())
    const message=bytes()
    assert.equal(value,message.length)
    assert(mem.subarray(addr,addr+value).equals(message))
  }
  dispatched++
}
assert.equal(cursor,views.length)
console.log(dispatched,"Wasm node requests matched")
