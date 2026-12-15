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
  assert.equal(next(),slip)
  next()
  assert.equal(pos,end)
  trees++
}
console.log(trees,"Wasm trees,",checked,"nodes matched")
