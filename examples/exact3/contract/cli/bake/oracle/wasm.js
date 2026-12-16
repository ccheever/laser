const fs = require("node:fs")
const assert = require("node:assert/strict")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("bake.wasm"))).exports
const start = w.memory.grow(32) * 65536
const data = new DataView(w.memory.buffer)
const vectors = fs.readFileSync(process.argv[2], "utf8").split("\n").filter(Boolean)
let pos
function slice(bytes) {
  const descriptor = pos
  const p = pos + 8
  data.setUint32(descriptor, p, true)
  data.setUint32(descriptor + 4, bytes.length, true)
  new Uint8Array(w.memory.buffer, p, bytes.length).set(bytes)
  pos = (p + bytes.length + 7) & ~7
  return descriptor
}
function computedStatus(a,d,n,shortNodes=0,shortRows=0) {
  const nodes=slice(Buffer.alloc(n*16)), rows=slice(Buffer.alloc(n*16))
  data.setUint32(nodes+4,2*n-shortNodes,true)
  data.setUint32(rows+4,4*n-shortRows,true)
  return w.laser_cli_layout_computed(a,d,nodes,rows,start)
}
function batchStatus(a,d,len,shortKids=false,short="") {
  function loan(n,width){
    const ptr=slice(Buffer.alloc(n*width))
    data.setUint32(ptr+4,n,true)
    return ptr
  }
  const n=Math.floor(len/32), m=Math.floor(len/4)
  return w.laser_cli_bake_batch(a,d,loan(short==="ops"?0:8*n,4),loan(shortKids?0:m,4),loan(short==="nodes"?0:2*n,8),loan(2*n,8),
                                loan(m,4),loan(n,4),loan(n,8),start)
}
for (const line of vectors) {
  const [kind, s, ans] = line.split("\t")
  const input = Buffer.from(s,"hex"), expected = Buffer.from(ans==="-"?"":ans,"hex")
  for (const n of expected.length ? [expected.length,expected.length-1] : [0]) {
    pos = start+8
    const a = slice(input), d = slice(Buffer.alloc(n,0xaa))
    data.setBigInt64(start,-999n,true)
    if(kind==="computed"){
      assert.equal(computedStatus(a,d,Math.floor(input.length/40)),0)
    }else if(kind==="text_leaf"){
      assert.equal(textStatus(a,d,input.length-48,input.length-48),0)
    }else if(kind==="batch"){
      assert.equal(batchStatus(a,d,input.length),0)
    }else{
      assert.equal(w["laser_cli_"+({catalog:"bake_catalog_entry",fragments:"layout_fragments",members:"tree_members_entry",memo:"bake_memo_entry",turn:"bake_turn",live:"bake_live",projection:"bake_projection",batch:"bake_batch",flags:"bake_flags",leases:"bake_leases",leaf:"layout_leaf",slot:"tree_slot",resource:"bake_read",scope:"bake_scope",dimension:"layout_dimension",frames:"tree_frames",preorder:"bake_preorder_ids",request:"lint_request",finite:"bake_check_finite_args",schedule:"bake_schedule",closure:"bake_store_closure",measure:"layout_measure",tree:"tree_builder_new",lint:"lint_at",facts:"host_fact_answer",page:"page_answer",clock:"resources_reading_clock",store:"bake_reads_store",ready:"bake_deps_ready"}[kind]||kind+"_shape")](a,d,start),0)
    }
    assert.equal(Number(data.getBigInt64(start,true)),n===expected.length?n:-1)
    if (n===expected.length) assert.deepEqual(Buffer.from(w.memory.buffer,d+8,n),expected)
  }
}
console.log("Wasm vectors",vectors.length)
if (process.argv[3] === "fast") process.exit(0)
// Invalid loans are an ABI concern. A Rust Plan cannot represent these.
function malformed(kind, input) {
  pos = start+8
  const a=slice(input),d=slice(Buffer.alloc(256))
  assert.equal(w["laser_cli_"+kind](a,d,start),0)
  assert.equal(Number(data.getBigInt64(start,true)),-2)
}
const plan=Buffer.from(vectors[0].split("\t")[1],"hex")
const [strings,types,fields,resources,names]=[4,8,12,16,88].map(i=>plan.readUInt32LE(i))
const sc=plan.readUInt32LE(strings),tc=plan.readUInt32LE(types),fc=plan.readUInt32LE(fields)
for(const fn of ["midi_shape","activities_shape"]){
  for(let n=0;n<plan.length;n++) malformed(fn,plan.subarray(0,n))
  for(const [off,v] of [[4,plan.length],[88,plan.length+1],[strings+8,255],[resources+4,sc],
                       [names,sc],[resources+8,tc],[types+8,tc],[types+12,fc+1],
                       [types+16,fc+1],[types+20,sc],[fields+4,sc],[fields+8,tc]]) {
    const b=Buffer.from(plan)
    b.writeUInt32LE(v,off)
    malformed(fn,b)
  }
  const wrap=Buffer.from(plan)
  wrap.writeUInt32LE(1,types+12)
  wrap.writeUInt32LE(0xffffffff,types+16)
  malformed(fn,wrap)
  // Zero resource rows at the last possible directory location.
  const tailTable=Buffer.concat([plan,words(0)])
  tailTable.writeUInt32LE(plan.length,16)
  resultCode(fn,tailTable,0)
  malformed(fn,tailTable.subarray(0,-1))
  const finalEmpty=Buffer.concat([plan,plan.subarray(strings,types),words(0)])
  finalEmpty.writeUInt32LE(plan.length,4)
  finalEmpty.writeUInt32LE(sc+1,plan.length)
  resultCode(fn,finalEmpty,0)
  malformed(fn,finalEmpty.subarray(0,-1))
  // An admitted final string may end at the last byte.
  const b=Buffer.concat([plan,plan.subarray(strings,types)])
  b.writeUInt32LE(plan.length,4)
  pos=start+8
  assert.equal(w["laser_cli_"+fn](slice(b),slice(Buffer.alloc(256)),start),0)
  assert.equal(data.getBigInt64(start,true),0n)
}
const flow=Buffer.from(vectors.find(x=>x.startsWith("clock\t")).split("\t")[1],"hex")
for(const fn of ["resources_reading_clock","bake_reads_store","bake_deps_ready"]){
  const pool=flow.readUInt32LE(28)+4+flow.readUInt32LE(flow.readUInt32LE(28))
  for(let n=0;n<pool;n++) malformed(fn,flow.subarray(0,n))
  for(let i=0;i<8;i++){
    const b=Buffer.from(flow)
    b.writeUInt32LE(0xffffffff,flow.readUInt32LE(i*4))
    malformed(fn,b)
  }
  for(const off of [flow.readUInt32LE(0)+4,flow.readUInt32LE(4)+8,
                     flow.readUInt32LE(8)+4,flow.readUInt32LE(8)+8,
                     flow.readUInt32LE(8)+20,flow.readUInt32LE(24)+4]){
    const b=Buffer.from(flow)
    b.writeUInt32LE(0xffffffff,off)
    malformed(fn,b)
  }
}
const bounds=Buffer.from(flow)
bounds.writeUInt32LE(flow.readUInt32LE(flow.readUInt32LE(20))+1,flow.readUInt32LE(8)+4)
malformed("resources_reading_clock",bounds)
const pages=Buffer.from(vectors.find(x=>x.startsWith("clock\t")&&Buffer.from(x.split("\t")[1],"hex").readUInt32LE(Buffer.from(x.split("\t")[1],"hex").readUInt32LE(16))>0).split("\t")[1],"hex")
pages.writeUInt32LE(0xffffffff,pages.readUInt32LE(16)+12)
malformed("resources_reading_clock",pages)
const error=Buffer.concat([Buffer.alloc(16,255),Buffer.from("refused")])
const failure=Buffer.concat([Buffer.alloc(4,255),Buffer.from("bake-layout\0the first frame does not lay out: refused")])
pos=start+8
const info=slice(error),message=slice(Buffer.alloc(failure.length))
assert.equal(w.laser_cli_lint_at(info,message,start),0)
assert.equal(Number(data.getBigInt64(start,true)),failure.length)
assert.deepEqual(Buffer.from(w.memory.buffer,message+8,failure.length),failure)
const lint=Buffer.from(vectors.find(x=>x.startsWith("lint\t")).split("\t")[1],"hex")
for(let n=0;n<16+88*lint.readUInt32LE(12);n++) malformed("lint_at",lint.subarray(0,n))
const surface=Buffer.from(vectors.find(x=>x.startsWith("facts\t")&&x.includes(Buffer.from("exactSurface").toString("hex"))).split("\t")[1],"hex")
function fact(b,cap,expected){
  pos=start+8
  const p=slice(b),d=slice(Buffer.alloc(cap))
  assert.equal(w.laser_cli_host_fact_answer(p,d,start),0)
  assert.equal(Number(data.getBigInt64(start,true)),expected)
}
fact(surface,0,-1)
for(const slot of [5,6,17]){
  const off=surface.readUInt32LE(slot*4)
  for(const [a,v] of [[slot*4,surface.length],[off,0xffffffff]]) {
    const b=Buffer.from(surface)
    b.writeUInt32LE(v,a)
    malformed("host_fact_answer",b)
  }
}
const args=surface.readUInt32LE(20)
const codeSize=surface.readUInt32LE(surface.readUInt32LE(68))
for(const offset of [args+4,args+8,surface.readUInt32LE(16)+12]){
  const b=Buffer.from(surface)
  b.writeUInt32LE(offset===args+4 ? codeSize+1 : offset===args+8 ? 0xffffffff : b.readUInt32LE(args),offset)
  malformed("host_fact_answer",b)
}
for(const shift of [0,4]) {
  const b=Buffer.concat([surface,Buffer.alloc(shift,32)])
  b.writeUInt32LE(codeSize,args+4)
  b.writeUInt32LE(0,args+8)
  const n=1+Buffer.byteLength("exactSurface takes exactly one string-literal surface name")
  fact(b,200,n)
}
const exact=Buffer.concat([surface,Buffer.alloc(4)])
exact.writeUInt32LE(surface.length,24)
fact(exact,200,Number(Buffer.from(vectors.find(x=>x.startsWith("facts\t")&&x.includes(Buffer.from("exactSurface").toString("hex"))).split("\t")[2],"hex").length))
const index=Buffer.from(vectors.find(x=>x.startsWith("tree\t")).split("\t")[1],"hex")
for(let n=0;n<index.length;n++) malformed("tree_builder_new",index.subarray(0,n))
for(const offset of [0,4,8,12,16]){
  const b=Buffer.from(index)
  b.writeUInt32LE(0xffffffff,offset)
  malformed("tree_builder_new",b)
}
for(const field of [72,76,80,84]){
  const b=Buffer.from(lint)
  b.writeUInt32LE(0xfffffffe,16+field)
  malformed("lint_at",b)
}
for(const [kind,fn] of [["measure","layout_measure"],["finite","bake_check_finite_args"],["schedule","bake_schedule"],["closure","bake_store_closure"]]){
  const buf=Buffer.from(vectors.find(x=>x.startsWith(kind+"\t")).split("\t")[1],"hex")
  const required=(kind==="schedule"||kind==="closure") ? buf.readUInt32LE(28)+4+buf.readUInt32LE(buf.readUInt32LE(28)) : buf.length
  for(let n=0;n<required;n++) malformed(fn,buf.subarray(0,n))
  const b=Buffer.from(buf)
  if(kind==="measure") b.writeUInt32LE(32,0)
  else if(kind==="finite") b[0]=7
  else b.writeUInt32LE(0xffffffff,b.readUInt32LE(28))
  malformed(fn,b)
}
for(const bytes of [[1,2],[8],[2,1,0,0,0,0xff],[6,255,255,255,255],[7,2,0,0,0,3],[0,0,0],[3,4]]){
  malformed("bake_check_finite_args",Buffer.from([6,1,0,0,0,...bytes]))
}
for(const [kind,fn] of [["request","lint_request"],["preorder","bake_preorder_ids"]]){
  const buf=Buffer.from(vectors.find(x=>x.startsWith(kind+"\t")).split("\t")[1],"hex")
  for(let n=0;n<buf.length;n++) malformed(fn,buf.subarray(0,n))
  const fields=kind==="request"?[0,4,8]:[0,4,8,12,16]
  for(const field of fields){
    const b=Buffer.from(buf)
    b.writeUInt32LE(0xfffffffe,field)
    malformed(fn,b)
  }
}
function resultCode(fn,buf,expected,size=256){
  pos=start+8
  const a=slice(buf),d=slice(Buffer.alloc(size))
  assert.equal(w["laser_cli_"+fn](a,d,start),0)
  assert.equal(Number(data.getBigInt64(start,true)),expected)
}
if(process.argv[3]==="audit"){
  for(const [length,cap,answer] of [
    [4294967295n,4294967295,4294967295n],
    [4294967295n,4294967294,-1n],
    [4294967296n,4294967295,-3n]
  ]){
    assert.equal(w.laser_cli_audit_finish(length,cap,start),0)
    assert.equal(data.getBigInt64(start,true),answer)
  }
}
const allFlags=Buffer.alloc(40)
allFlags.writeUInt32LE(31)
resultCode("layout_measure",allFlags,44)
// Sparse zero-initialized memory makes it possible to test the u32
// output-size limit without constructing or reading 214M tree rows.
// Place both descriptors, the output loan and the return word before
// the input. No payload page except the header needs to be touched.
function treeOverflow() {
  const count=214748365
  const size=20+count*16
  const first=start+64
  w.memory.grow(Math.ceil((first+size-w.memory.buffer.byteLength)/65536))
  const mem=new DataView(w.memory.buffer)
  mem.setUint32(start+8,first,true)
  mem.setUint32(start+12,size,true)
  mem.setUint32(start+16,start+24,true)
  mem.setUint32(start+20,8,true)
  for(let i=0;i<5;i++) mem.setUint32(first+4*i,i===0?count:0,true)
  assert.equal(w.laser_cli_tree_builder_new(start+8,start+16,start),0)
  assert.equal(mem.getBigInt64(start,true),-3n)
  // The byte-per-reader input fits. Four output flags no longer do.
  for(const [rows,want] of [[0x3fffffff,-1n],[0x40000000,-3n]]){
    mem.setUint32(start+12,8+rows,true)
    mem.setUint32(first,1,true)
    mem.setUint32(first+4,rows,true)
    assert.equal(w.laser_cli_bake_flags(start+8,start+16,start),0)
    assert.equal(mem.getBigInt64(start,true),want)
  }
  // Reuse the sparse loan for nested counts whose sum wraps u32.
  // Both counts individually fit the bytes left after their headers.
  mem.setUint32(start+12,15+0x80000001,true)
  for(const [offset,n] of [[0,1],[5,0x80000000],[10,0x80000001]]){
    mem.setUint8(first+offset,6)
    mem.setUint32(first+offset+1,n,true)
  }
  assert.equal(w.laser_cli_bake_check_finite_args(start+8,start+16,start),0)
  assert.equal(mem.getBigInt64(start,true),-2n)
}
resultCode("bake_preorder_ids",Buffer.alloc(12),0)
resultCode("lint_request",Buffer.alloc(20),0)
malformed("lint_request",words(0,0,1,0,0))
const absent=Buffer.alloc(28)
absent.writeUInt32LE(1,0)
absent.writeUInt32LE(1,8)
absent.writeUInt32LE(0xffffffff,12)
absent.writeUInt32LE(1,20)
absent.writeUInt32LE(1,24)
resultCode("bake_preorder_ids",absent,0)
malformed("bake_preorder_ids",words(1,0,1,1,0,0,1))
malformed("bake_preorder_ids",words(2,0,1,1,0,3,1,0,3,3))
malformed("bake_preorder_ids",words(1,0,1,0,1,3,3))
const missingFlags=Buffer.from(vectors.find(x=>x.startsWith("closure\t")).split("\t")[1],"hex")
missingFlags.writeUInt32LE(0,missingFlags.readUInt32LE(28))
malformed("bake_store_closure",missingFlags)
malformed("bake_schedule",missingFlags)
const outside=Buffer.from(vectors.find(x=>x.startsWith("schedule\t")&&pagesPresent(x)).split("\t")[1],"hex")
function pagesPresent(line){
  const b=Buffer.from(line.split("\t")[1],"hex")
  return b.readUInt32LE(b.readUInt32LE(16))>0
}
outside.writeUInt32LE(outside.readUInt32LE(outside.readUInt32LE(8)),outside.readUInt32LE(16)+4)
const rows=outside.readUInt32LE(outside.readUInt32LE(8))
resultCode("bake_schedule",outside,rows*8)
resultCode("bake_check_finite_args",Buffer.from([6,1,0,0,0,6,1,0,0,0,3]),0)
const badArg=Buffer.from(vectors.find(x=>x.startsWith("finite\t")&&!x.endsWith("-")).split("\t")[1],"hex")
for(let n=0;n<10;n++) resultCode("bake_check_finite_args",badArg,-1,n)
function diagnostic(id) {
  const x = vectors.find(line=>line.startsWith("lint\t")&&Buffer.from(line.split("\t")[1],"hex").readFloatLE(0)===390.5&&line.split("\t")[2].includes(Buffer.from(id).toString("hex")))
  return x.split("\t").slice(1).map(hex=>Buffer.from(hex,"hex"))
}
const [press,zero]=diagnostic("bake-zero-size")
const [unbounded]=diagnostic("bake-scroll-unbounded")
for(const field of [72,84]){
  const broken=Buffer.from(press)
  const suffix=16+88*broken.readUInt32LE(12)
  broken.writeUInt32LE(0xffffffff,suffix+broken.readUInt32LE(16+field))
  malformed("lint_at",broken)
}
for(const field of [36,64]){
  const changed=Buffer.from(unbounded)
  const row=16+88
  if(field===36) changed.writeFloatLE(1,row+field)
  else {
    changed.writeUInt32LE(1,row+field)
    changed.writeFloatLE(2,row+68)
  }
  resultCode("lint_at",changed,0)
}
const missingAncestor=Buffer.from(press)
missingAncestor.writeUInt32LE(1234,16+88+4)
resultCode("lint_at",missingAncestor,zero.length)
const sibling=Buffer.from(press.subarray(16,16+88))
sibling.writeUInt32LE(3,0)
sibling.writeUInt32LE(1,4)
sibling.writeUInt32LE(2,12)
const extended=Buffer.concat([press.subarray(0,192),sibling,press.subarray(192)])
extended.writeUInt32LE(3,12)
resultCode("lint_at",extended,zero.length)
const nanViewport=Buffer.from(press)
nanViewport.writeFloatLE(NaN,0)
const nanMessage=Buffer.from(zero.toString().replace("390×","NaN×"))
pos=start+8
const nanIn=slice(nanViewport),nanOut=slice(Buffer.alloc(nanMessage.length))
assert.equal(w.laser_cli_lint_at(nanIn,nanOut,start),0)
assert.equal(Number(data.getBigInt64(start,true)),nanMessage.length)
assert.deepEqual(Buffer.from(w.memory.buffer,nanOut+8,nanMessage.length),nanMessage)
function words(...values) {
  const b=Buffer.alloc(values.length*4)
  values.forEach((v,i)=>b.writeUInt32LE(v,4*i))
  return b
}
// The kernel clamps Env lengths before lending them. Supply the raw
// boundary bit patterns directly to exercise the consumer's fallback.
for(const bits of [0x7f7fffff,0x7f800000,0x7f800001,0x7fc00000,0xff800000]){
  pos=start+8
  const a=slice(words(8,bits,0)),d=slice(Buffer.alloc(20,0xaa))
  assert.equal(w.laser_cli_layout_dimension(a,d,start),0)
  assert.equal(data.getBigInt64(start,true),20n)
  const expected=bits===0x7f7fffff?words(4,bits,0,0,0):Buffer.alloc(20)
  assert.deepEqual(Buffer.from(w.memory.buffer,d+8,20),expected)
}
for(let n=0;n<4;n++) malformed("tree_slot",Buffer.alloc(n))
malformed("tree_slot",Buffer.alloc(5))
malformed("tree_slot",words(0,2,0,0))
for(let n=0;n<5;n++) malformed("layout_leaf",Buffer.alloc(n))
malformed("layout_leaf",Buffer.alloc(6))
for(let i=1;i<=4;i++){
  const b=Buffer.alloc(5)
  b[i]=2
  malformed("layout_leaf",b)
}
// A preceding Jump equal to the conditional target has no effect.
// The store at pc 16 is covered only by a strictly later branch end.
const selfJump="07000000001d280000001e0a000000242200000000"
const branch=Buffer.from(vectors.find(x=>x.startsWith("clock\t")&&x.split("\t")[1].endsWith(selfJump)).split("\t")[1],"hex")
for(const end of [9,10,11,16,17]){
  branch.writeUInt32LE(end,branch.length-21+6)
  pos=start+8
  const a=slice(branch),d=slice(Buffer.alloc(2,0xaa))
  assert.equal(w.laser_cli_resources_reading_clock(a,d,start),0)
  assert.equal(data.getBigInt64(start,true),2n)
  assert.deepEqual(Buffer.from(w.memory.buffer,d+8,2),Buffer.of(0,Number(end>16)))
}
// A same-width source decoy cannot seed the clock. An unknown
// instruction ends the action before its final store.
for(const mode of ["source","opcode"]){
  const b=Buffer.from(branch)
  if(mode==="source"){
    const name=b.indexOf(Buffer.from("exactTime"))
    assert(name>=0)
    b[name+8]=0x75
  }else b[b.length-5]=0xff
  pos=start+8
  const a=slice(b),d=slice(Buffer.alloc(2,0xaa))
  assert.equal(w.laser_cli_resources_reading_clock(a,d,start),0)
  assert.equal(data.getBigInt64(start,true),2n)
  assert.deepEqual(Buffer.from(w.memory.buffer,d+8,2),Buffer.of(0,0))
}
resultCode("tree_frames",words(0,0xffffffff,0,1,0,0),0)
resultCode("tree_frames",words(0,0xffffffff,1,1,0,0),-3)
const loanFrames=words(2,0,1,5,32,1)
const loanScope=words(6,1,1,3,0,0,1,1,0,1)
// A slot and a component argument need not have the same ID.
resultCode("bake_scope",loanScope,4)
resultCode("bake_scope",words(6,0,1,3,0,0,1,1,0,1),0)
resultCode("bake_scope",words(5,1,1,3,0,0,1,1,0,1),0)
resultCode("bake_scope",words(6,1,1,3,0,0,0,1,1),4)
const loanRead=Buffer.from([9,1,1,1,1,1,0,0,0,65,0,0,0,0,1,0,0,0,66])
// Exactly four bytes remain for the final empty reason's length.
const emptyReason=Buffer.concat([Buffer.of(9,0,0,0,1),words(0,0,0)])
resultCode("bake_read",emptyReason,22,22)
resultCode("bake_read",emptyReason,-1,21)
malformed("bake_read",emptyReason.subarray(0,16))
for(const [fn,loan,fields] of [
  ["tree_frames",loanFrames,[[0,3],[12,6],[20,2]]],
  ["layout_dimension",words(8,0,0),[[0,9]]],
  ["bake_scope",loanScope,[[0,7],[8,2],[12,4],[24,3],[28,2]]],
  ["bake_read",loanRead,[[5,15],[9,255],[18,255]]]
]){
  for(let n=0;n<loan.length;n++) malformed(fn,loan.subarray(0,n))
  malformed(fn,Buffer.concat([loan,Buffer.of(0)]))
  for(const [offset,value] of fields) {
    const b=Buffer.from(loan)
    b[offset]=value
    malformed(fn,b)
  }
}
for(let i=0;i<5;i++){
  const b=Buffer.from(loanRead)
  b[i]=i===0?12:2
  malformed("bake_read",b)
}
resultCode("tree_frames",words(1,0xfffffffe,2,4,0,0),-3)
resultCode("tree_frames",words(1,0xfffffffe,1,4,0,0),12)
malformed("bake_scope",words(0,0,2,0,0,0,1,0,0,0,0,0,0))
for(const n of [65535,65536,65537]){
  const deep=Buffer.alloc(12+20*n)
  deep.writeUInt32LE(1)
  deep.writeUInt32LE(n,8)
  resultCode("bake_scope",deep,n<=65535?4:0)
  deep.writeUInt32LE(0)
  deep.writeUInt32LE(1,4)
  deep.writeUInt32LE(1,16+20*(n-1))
  resultCode("bake_scope",deep,n<=65536?4:0)
}
function answer(fn,b,wanted){
  pos=start+8
  const a=slice(b),d=slice(Buffer.alloc(wanted.length,0xaa))
  assert.equal(w["laser_cli_"+fn](a,d,start),0)
  assert.equal(Number(data.getBigInt64(start,true)),wanted.length)
  assert.deepEqual(Buffer.from(w.memory.buffer,d+8,wanted.length),wanted)
}
const unusedSlot=Buffer.from(surface)
unusedSlot.writeUInt32LE(0xffffffff,7*4)
answer("host_fact_answer",unusedSlot,Buffer.from(vectors.find(x=>x.startsWith("facts\t"+surface.toString("hex")+"\t")).split("\t")[2],"hex"))
for(const depth of [32,33]){
  const types=[words(depth+1)], fields=[words(depth)]
  for(let i=0;i<depth;i++){
    types.push(words(6,0xffffffff,i,1,2))
    fields.push(words(1,i+1))
  }
  types.push(words(2,0xffffffff,0,0,0))
  const off=surface.readUInt32LE(88), ty=Buffer.concat(types), fs=Buffer.concat(fields)
  const b=Buffer.concat([surface.subarray(0,off),ty,fs,surface.subarray(off)])
  b.writeUInt32LE(off,8)
  b.writeUInt32LE(off+ty.length,12)
  b.writeUInt32LE(off+ty.length+fs.length,88)
  b.writeUInt32LE(0,b.readUInt32LE(16)+8)
  const wanted=depth===33
    ? Buffer.concat([Buffer.of(3),Buffer.from("record"+".text".repeat(33)+": shape exceeds depth 32")])
    : Buffer.concat([Buffer.of(1),...Array(32).fill(Buffer.of(7,1,0,0,0)),Buffer.of(2,0,0,0,0)])
  answer("host_fact_answer",b,wanted)
}
// Supply activity and MIDI field names on an unrelated source.
const time=Buffer.from(vectors.find(x=>x.startsWith("facts\t")&&x.includes(Buffer.from("exactTime").toString("hex"))).split("\t")[1],"hex")
const ty=time.readUInt32LE(8)+4+20*time.readUInt32LE(time.readUInt32LE(16)+8)
const field=time.readUInt32LE(12)+4+8*time.readUInt32LE(ty+8)
for(const name of ["linked","state"]){
  const off=time.readUInt32LE(88)
  const b=Buffer.concat([time.subarray(0,off),time.subarray(time.readUInt32LE(4),time.readUInt32LE(8)),
                         words(name.length),Buffer.from(name),time.subarray(off)])
  b.writeUInt32LE(b.length-time.length+off,88)
  b.writeUInt32LE(off,4)
  b.writeUInt32LE(b.readUInt32LE(off),field)
  b.writeUInt32LE(b.readUInt32LE(off)+1,off)
  b.writeUInt32LE(1,ty+12)
  answer("host_fact_answer",b,Buffer.concat([Buffer.of(3),Buffer.from("exactTime has no field `"+name+"`")]))
}
const emptyRecord=Buffer.from(time)
emptyRecord.writeUInt32LE(0,ty+12)
answer("host_fact_answer",emptyRecord,Buffer.of(1,7,0,0,0,0))
fact(emptyRecord,5,-1)
for(const badLocale of [false,true]){
  const bad=Buffer.concat([time,Buffer.of(badLocale?0:255)])
  if(badLocale) bad[time.readUInt32LE(88)+time.readUInt32LE(time.readUInt32LE(16))*4+78]=255
  malformed("host_fact_answer",bad)
}
const invalidPage=Buffer.from(vectors.find(x=>x.startsWith("page\t")).split("\t")[1],"hex")
invalidPage.writeUInt32LE(0xffffffff,88)
malformed("page_answer",invalidPage)
const invalidKey=Buffer.from(press)
invalidKey.writeUInt32LE(0xffffffff,192+invalidKey.readUInt32LE(104+84)+4)
malformed("lint_at",invalidKey)
malformed("lint_at",Buffer.concat([Buffer.alloc(16,255),Buffer.of(0xff)]))
const prop=Buffer.from(press)
prop.writeUInt32LE(0xffffffff,192+prop.readUInt32LE(104+84)+12)
malformed("lint_at",prop)
const placeholder=Buffer.concat([press,words(11),Buffer.from("placeholder")])
placeholder.writeUInt32LE(press.length-192,16+80)
resultCode("lint_at",placeholder,0)
// A hidden sibling does not hide the pressable. A nested replaced
// descendant suppresses the warning even with a non-replaced parent.
const middle=Buffer.from(press.subarray(16,104))
middle.writeUInt32LE(3,0)
middle.writeUInt32LE(1,4)
middle.writeUInt32LE(1,28)
const hidden=Buffer.concat([press.subarray(0,104),middle,press.subarray(104)])
hidden.writeUInt32LE(3,12)
answer("lint_at",hidden,zero)
middle.writeUInt32LE(2,4)
middle.writeUInt32LE(0,28)
const child=Buffer.concat([press.subarray(0,192),middle,press.subarray(192)])
child.writeUInt32LE(3,12)
answer("lint_at",child,zero)
const nested=Buffer.concat([child.subarray(0,280),middle,child.subarray(280)])
nested.writeUInt32LE(4,12)
nested.writeUInt32LE(4,280)
nested.writeUInt32LE(3,284)
for(const node of [2,10]){
  nested.writeUInt32LE(node,292)
  resultCode("lint_at",nested,0)
}
const large=Buffer.from(press)
large.writeFloatLE(2**25,0)
answer("lint_at",large,Buffer.from(zero.toString().replace("390×","33554432×")))
// The resource table accepts arbitrary UTF-8 names, including empty.
const catHeader=(op,n)=>Buffer.concat([Buffer.of(op),words(n)])
const rawCatalog=Buffer.concat([catHeader(0,1),Buffer.of(1,1,1,1),words(1),Buffer.of(97)])
const packedCatalog=Buffer.concat([words(1),Buffer.of(15),words(1),Buffer.of(97)])
const queryCatalog=Buffer.concat([catHeader(2,1),words(1),Buffer.of(97),packedCatalog.subarray(4)])
answer("bake_catalog_entry",rawCatalog,packedCatalog)
answer("bake_catalog_entry",queryCatalog,Buffer.of(0,0,0,0,1,1,1))
answer("bake_catalog_entry",Buffer.concat([catHeader(0,1),words(0,0)]),Buffer.concat([words(1),Buffer.alloc(5)]))
for(const b of [rawCatalog,queryCatalog]){
  for(let n=0;n<b.length;n++) malformed("bake_catalog_entry",b.subarray(0,n))
  malformed("bake_catalog_entry",Buffer.concat([b,Buffer.of(0)]))
  for(const off of b===rawCatalog?[0,5,6,7,8,9,13]:[0,5,9,10,11,15]){
    const invalid=Buffer.from(b)
    invalid[off]=255
    malformed("bake_catalog_entry",invalid)
  }
}
malformed("bake_catalog_entry",Buffer.concat([catHeader(1,1),Buffer.of(16),words(0)]))
malformed("bake_catalog_entry",catHeader(4,0))
for(let i=5;i<=8;i++){
  const invalid=Buffer.from(rawCatalog)
  invalid[i]=2
  malformed("bake_catalog_entry",invalid)
}
malformed("bake_preorder_ids",words(2,0,0,0,0,3,0,0,3))
malformed("bake_preorder_ids",words(1,0,0,0,0,0))
if(process.argv[3]==="audit"){
  assert.equal(w.laser_cli_audit_index(start),0)
  assert.equal(data.getUint32(start,true),1)
}
resultCode("bake_catalog_entry",Buffer.concat([catHeader(2,0),words(0)]),0)
malformed("bake_catalog_entry",Buffer.concat([catHeader(2,0),Buffer.alloc(3)]))
const fragment=words(1,2,3,4,2,3,0,0,64,128,0)
for(let i=0;i<fragment.length;i++) malformed("layout_fragments",fragment.subarray(0,i))
answer("layout_fragments",fragment,words(4,0,0,0x3f800000,0x40000000))
const fragmentRow=fragment.subarray(16)
malformed("layout_fragments",Buffer.concat([fragment,fragmentRow]))
malformed("layout_fragments",Buffer.concat([words(2,2,3,4,2,3,5),fragmentRow]))
for(const n of [1,0xffffffff]){
  const missing=Buffer.from(fragment)
  missing.writeUInt32LE(n,40)
  malformed("layout_fragments",missing)
}
const memberRows=[0,5,0,4,0,6,3,7,1,6,2,9]
const members=(op,parent,arm)=>words(op,parent,arm,1,3,8,...memberRows,6,17,5,19,6,25)
for(let i=0;i<20;i++) malformed("tree_members_entry",Buffer.alloc(i))
answer("tree_members_entry",members(0,0,6),words(3,7))
answer("tree_members_entry",members(1,0,6),words(17,25))
answer("tree_members_entry",members(2,0,6),words(8))
resultCode("tree_members_entry",members(2,1,6),0)
resultCode("tree_members_entry",members(0,0,7),0)
malformed("tree_members_entry",members(3,0,6))
malformed("tree_members_entry",members(1,0,6).subarray(0,-1))
malformed("tree_members_entry",words(0,0,0,1,0))
malformed("tree_members_entry",words(0,0,0,0,1))
malformed("tree_members_entry",words(0,0,0,0,1,0,0,4,0))
resultCode("tree_members_entry",words(0,0,0,0,0),0)
answer("tree_members_entry",words(0,0,0,0,1,0,0,3,0),words(3,0))
// Reuse one backing across calls, as the live evaluator does.
function memoRequest(count,op,id){
  return Buffer.concat([words(count),Buffer.of(op),words(id)])
}
function memoStep(state,op,id,wanted){
  pos=start+8
  const a=slice(memoRequest(2,op,id)),d=slice(state)
  assert.equal(w.laser_cli_bake_memo_entry(a,d,start),0)
  assert.equal(Number(data.getBigInt64(start,true)),wanted===null?-2:16)
  const next=Buffer.from(new Uint8Array(w.memory.buffer,d+8,16))
  if(wanted!==null) assert.deepEqual(next,wanted)
  return next
}
const none=0xffffffff
const blank=words(none,0,none,none)
const oneMemo=words(0,1,none,0)
const twoMemo=words(1,2,1,0)
let memo=memoStep(Buffer.alloc(16,123),0,0,blank)
memo=memoStep(memo,2,1,oneMemo)
memo=memoStep(memo,1,1,oneMemo)
memo=memoStep(memo,3,1,words(none,1,none,0))
memo=memoStep(memo,2,0,twoMemo)
memo=memoStep(memo,2,0,twoMemo)
memo=memoStep(memo,1,1,words(0,2,1,0))
memo=memoStep(memo,0,0,blank)
memoStep(memo,4,0,null)
memoStep(memo,2,2,null)
memoStep(words(none,3,none,none),1,0,null)
memoStep(words(none,2,none,none),2,0,null)
memoStep(words(none,1,1,none),1,0,null)
const reset=memoRequest(0,0,0)
for(let i=0;i<reset.length;i++) malformed("bake_memo_entry",reset.subarray(0,i))
malformed("bake_memo_entry",Buffer.concat([reset,Buffer.of(1)]))
answer("bake_memo_entry",reset,words(none,0))
resultCode("bake_memo_entry",memoRequest(1073741821,0,0),-1)
resultCode("bake_memo_entry",memoRequest(1073741822,0,0),-3)

function textStatus(a,d,bytes,count) {
  const marks=slice(Buffer.alloc(bytes,0xab))
  const glyphs=slice(Buffer.alloc(4*count,0xab))
  data.setUint32(glyphs+4,count,true)
  return w.laser_cli_layout_text(a,d,marks,glyphs,start)
}
function checkText(input,bytes,count,want) {
  pos=start+8
  const a=slice(input),d=slice(Buffer.alloc(44))
  assert.equal(textStatus(a,d,bytes,count),0)
  assert.equal(Number(data.getBigInt64(start,true)),want)
}
const textHeader=Buffer.alloc(48)
for(let i=0;i<48;i++) checkText(textHeader.subarray(0,i),0,0,-2)
for (const [at,value] of [[0,16],[16,3]]){
  const b=Buffer.from(textHeader)
  b.writeUInt32LE(value,at)
  checkText(b,0,0,-2)
}
const lastText=Buffer.from(textHeader)
lastText.writeUInt32LE(15,0)
lastText.writeUInt32LE(2,16)
checkText(lastText,0,0,44)
checkText(Buffer.concat([lastText,Buffer.of(255)]),1,1,-2)
const oneText=Buffer.concat([textHeader,Buffer.of(65)])
checkText(oneText,0,1,-1)
checkText(oneText,1,0,-1)
checkText(oneText,1,1,44)
// The shared tables are opaque between calls. Check malformed row
// lengths before any shared helper with a precondition is invoked.
for(const [fn,min] of [["bake_turn",68],["bake_live",36],["bake_projection",20]]){
  for(let n=0;n<min;n++)malformed(fn,Buffer.alloc(n))
  malformed(fn,Buffer.alloc(min+1))
  malformed(fn,Buffer.alloc(min,255))
}
const sessionWords=[0,0,0,0,0,0,0,0,0,0,0,1]
const oldResource=[none,none,0,0]
const stateWords=[...sessionWords,...oldResource]
const askTurn=(op,a,b,c,d,rows=stateWords)=>words(op,a,b,c,d,...rows)
for(const [op,a,b,c,d] of [[13,0,0,0,0],[3,0,3,1,0],[5,1,2,0,0],[5,0,3,0,4],[10,0,none,0,0]]){
  malformed("bake_turn",askTurn(op,a,b,c,d))
}
for(const k of [14,15]){
 const bad=stateWords.slice()
 bad[k]=2
 malformed("bake_turn",askTurn(6,0,0,0,0,bad))
}
const readyWords=[4,...stateWords.slice(1)]
answer("bake_turn",askTurn(0,0,0,0,0),words(...readyWords))
for(const row of [[1,5,1],[0,5,2],[0,5,0,1]]){
 malformed("bake_turn",askTurn(3,row[0],row[1],row[2],row[3]||0,readyWords))
}
answer("bake_turn",askTurn(3,0,none,1,0,readyWords),words(0,1,...stateWords.slice(2)))
const twoFacts=[4,0,...sessionWords.slice(2,11),2,...oldResource,...oldResource,none,0,72]
const partialFacts=[4,1,...twoFacts.slice(2,12),11,none,0,0,...oldResource,none,0,72]
answer("bake_turn",askTurn(3,0,11,1,0,twoFacts),words(...partialFacts))
answer("bake_turn",askTurn(3,1,none,0,0,partialFacts),words(1,...partialFacts.slice(1)))
answer("bake_turn",askTurn(3,1,none,1,0,partialFacts),words(0,2,...partialFacts.slice(2,-1),none))
const local=[...stateWords,0,0,none]
answer("bake_turn",askTurn(10,0,6,0,0,local),words(...local))
malformed("bake_turn",askTurn(11,0,0,0,0,[...stateWords,none,none,0]))
const event=(tag,key=0,value=0)=>[tag,key,value,0,0,0,0]
const liveRequest=(op,key,live,...events)=>words(op,key,0,0,0,0,0,0,live,...events.flat())
for(const req of [liveRequest(11,0,0),liveRequest(4,0,0),liveRequest(3,0,1),
 liveRequest(3,0,none,event(4)),liveRequest(3,0,none,event(0),event(5)),
 liveRequest(3,0,none,event(0),event(7)),liveRequest(3,0,none,event(0),event(4,0,none)),
 words(1,0,0,0,0,0,1,0,0),words(1,0,0,0,0,0,0,1,0)])malformed("bake_live",req)
const shadow=[event(3,8,7),event(5,2,7),event(6,2,22),event(4,2,32),event(3,8,6),event(5,2,11)]
answer("bake_live",liveRequest(1,2,none,...shadow),words(4,11,1,0,0))
answer("bake_live",liveRequest(1,2,1,...shadow),words(0,22,1,0,0))
answer("bake_live",liveRequest(0,2,none,...shadow),words(0,32,2,0,0))
answer("bake_live",liveRequest(9,8,none,...shadow),words(1))
answer("bake_live",liveRequest(4,0,none,...shadow),words(1,...shadow.slice(0,4).flat()))
const stageRows=[1,1,0,12,1]
for(const req of [[0,0,...stageRows],[1,none,0,0,0],[2,0,...stageRows],[2,2,...stageRows],
 [3,0,...stageRows],[3,2,...stageRows,0,0,0],[4,1,1,0,0,none],[5,0,0,1,0],[6,0,0,0,1],
 [7,0,0,0,0,3],[8,0,0,0,0],[1,1,1,1,0,42,2],[0,0,none,0,0]]){
 malformed("bake_projection",words(...req))
}
answer("bake_projection",words(3,1,...stageRows,0,0,1,1,0,0,1,1),words(23,...stageRows))
answer("bake_projection",words(3,0,...stageRows,0,0,1,1,0,0,1,1),words(0,0,0,1,1,0,0,1,1))
for(const [op,tag] of [[6,1],[8,2]]){
  answer("bake_live",liveRequest(op,0,none,event(tag,31,42)),words(42))
  answer("bake_live",liveRequest(op,0,none,event(0,31,42)),Buffer.alloc(0))
}
for(const input of [Buffer.alloc(0),Buffer.alloc(3),Buffer.alloc(5),words(1),words(none),
  words(1,5,0,0,0,0,0,0,0),words(1,3,1,0,0,0,0,0,1)]){
  pos=start+8
  const a=slice(input),d=slice(Buffer.alloc(96))
  assert.equal(batchStatus(a,d,input.length),0)
  assert.equal(data.getBigInt64(start,true),-2n)
}
for(const n of [0,1,2,3,4]){
  pos=start+8
  const input=words(1,4,8,0,0,0,0,0,0)
  const a=slice(input),d=slice(Buffer.alloc(n))
  assert.equal(batchStatus(a,d,input.length),0)
  assert.equal(data.getBigInt64(start,true),-1n)
}
{
  pos=start+8
  const input=words(1,3,8,0,0,0,0,0,1,7)
  const a=slice(input),d=slice(Buffer.alloc(96))
  assert.equal(batchStatus(a,d,input.length,true),0)
  assert.equal(data.getBigInt64(start,true),-2n)
}
for(const [fn,min] of [["bake_flags",8],["bake_leases",16]]){
 for(let n=0;n<min;n++)malformed(fn,Buffer.alloc(n))
}
const joined=(...arrays)=>Buffer.concat(arrays)
const lease=(op,key,old,bytes=Buffer.alloc(0))=>joined(words(op,key,2,old.length),old,bytes)
const noValues=joined(blank,words(0,0))
const oneValue=joined(oneMemo,words(0,0,1),Buffer.of(3))
const bothValues=joined(twoMemo,words(0,5,1),Buffer.of(3),words(2),Buffer.of(1,1))
answer("bake_leases",lease(1,0,oneValue),Buffer.alloc(0))
answer("bake_leases",lease(2,0,oneValue,Buffer.of(1,1)),bothValues)
answer("bake_leases",lease(1,1,bothValues),Buffer.of(3))
answer("bake_leases",lease(1,0,bothValues),Buffer.of(1,1))
answer("bake_leases",lease(2,1,bothValues,Buffer.of(4)),joined(words(0,2,1,0,11,5,1),Buffer.of(3),words(2),Buffer.of(1,1),words(1),Buffer.of(4)))
for(const input of [words(3,0,0,0),words(0,0,0,1),words(0,0,0,0,1),lease(0,0,noValues),
 lease(1,2,noValues),lease(2,0,noValues),lease(1,0,noValues,Buffer.of(3)),lease(2,0,blank)]){
 malformed("bake_leases",input)
}
for(const [at,v] of [[4,3],[8,1],[16,5],[16,6],[24,2]]){
 const bad=Buffer.from(oneValue)
 bad.writeUInt32LE(v,at)
 malformed("bake_leases",lease(1,0,bad))
}
resultCode("bake_leases",words(0,0,536870911,0),-3)
resultCode("bake_leases",words(0,0,536870910,0),-1)
for(const input of [words(3,0),words(1,1),words(2,1,0),joined(words(1,1),Buffer.of(2)),joined(words(1,0),Buffer.of(0)),
 ...[[1,0,1],[0,4,0],[0,0,2]].map(([i,c,v])=>joined(words(1,1),Buffer.of(0),words(i),Buffer.of(c,v)))]) malformed("bake_flags",input)
answer("bake_flags",joined(words(1,1),Buffer.of(1)),Buffer.of(0,1,0,0))
answer("bake_flags",joined(words(0,1),Buffer.of(1)),Buffer.of(1))
malformed("bake_leases",lease(3,0,noValues,Buffer.of(3)))
malformed("bake_leases",lease(1,2,oneValue))
malformed("bake_leases",lease(1,1,words(0,3,1,0,4,4,4,0)))
answer("bake_leases",lease(1,1,words(0,1,none,0,0,0,0)),Buffer.alloc(0))
for(const [field,code] of [["ops",-1n],["nodes",-2n]]){
  pos=start+8
  const input=words(1,0,1,0,0,0,0,0,0)
  const a=slice(input),d=slice(Buffer.alloc(96))
  assert.equal(batchStatus(a,d,input.length,false,field),0)
  assert.equal(data.getBigInt64(start,true),code)
}
// Document, child, parent. Distinct carriers check each mask, own
// precedence, written flags, two-pass starts and the document fallback.
function inherited(input,expected,shortNodes=0,shortRows=0) {
  pos=start+8
  const a=slice(input),d=slice(Buffer.alloc(8))
  const n=Math.floor(input.length/40)
  assert.equal(computedStatus(a,d,n,shortNodes,shortRows),0)
  assert.equal(Number(data.getBigInt64(start,true)),typeof expected==="number"?expected:8)
  if(Buffer.isBuffer(expected)) assert.deepEqual(Buffer.from(w.memory.buffer,d+8,8),expected)
}
const origin=words(0,0,0,0,1,0x80000000,0,11,0,13)
const parentRow=words(1,0,0,0,0,23,1,29,1,31)
const cascade=Buffer.concat([words(2,1,37),origin,parentRow])
inherited(cascade.subarray(0,52),words(1,37))
inherited(cascade,words(0,37))
inherited(cascade, -1,1,0)
inherited(cascade, -1,0,1)
for(let length=0;length<52;length++) inherited(cascade.subarray(0,length),-2)
inherited(cascade.subarray(0,53),-2)
for(const [field,value,dir,font] of [[12,3,1,0x80000000],[20,2,0,11],[24,3,0,13],[60,2,0,29],[64,2,0,31],[0,0,0,0x80000000]]) {
  const b=Buffer.from(cascade)
  b.writeUInt32LE(value,field)
  inherited(b,words(dir,font))
  b.writeUInt32LE(2,16)
  if(field===20 || field===24) inherited(b,words(0,37))
}
for(const at of [0,4,12,16,20,24,28,36,44,52,68]){
  const b=Buffer.from(cascade)
  b.writeUInt32LE(4,at)
  inherited(b,-2)
}
treeOverflow()
