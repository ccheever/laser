// Rust regenerates this capture during cursor/check.sh. Its byte-for-byte
// comparison against the same archive is required before publishing.
const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
const zlib = require("node:zlib")
const archive = zlib.gunzipSync(fs.readFileSync(path.join(__dirname, "vectors/repairs.lsrk.gz"))).toString()
const encoded = /^const CS_CURSOR_STATEMENTS: Slice\[u8\]=b"((?:\\x[0-9a-f]{2})+)"$/m.exec(archive)
assert(encoded)
const vectors = Buffer.from(encoded[1].replaceAll("\\x",""), "hex")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("graph.wasm"))).exports
const heap = api.memory.grow(2) * 65536
const data = Buffer.from(api.memory.buffer)
const result = heap + 512
let next = heap + 1024, pair = heap
function loan(count, width=4) {
  const descriptor = pair, start = next
  data.writeUInt32LE(start,pair)
  data.writeUInt32LE(count,pair+4)
  pair += 8
  next += Math.ceil(Math.max(1,count*width)/8)*8
  assert(next<=data.length && pair<=result)
  return {descriptor,start,word:i=>data.readUInt32LE(start+4*i)}
}
const source=loan(1024,1), raw=loan(4096), tokens=loan(4096), errors=loan(128)
const text=loan(2048,1), stack=loan(4096), aliases=loan(0), names=loan(0,1)
const state=loan(24), rows=loan(2048), cells=loan(2048,8), ranges=loan(1024)
const kinds=loan(512,1), edges=loan(1024), buf=loan(4096,1), side=loan(1024)
const events=loan(1024), msg=loan(2048,1), maps=loan(1024)
const args=[tokens,text,aliases,names,state,rows,cells,ranges,kinds,edges,buf,stack,side,events,msg,maps].map(x=>x.descriptor)
let offset=0, success=0, refused=0, requests=0
function word() {
  const n=vectors.readUInt32LE(offset)
  offset+=4
  return n
}
function bytes() {
  const n=word()
  offset+=n
  return vectors.subarray(offset-n,offset)
}
const failures = {
  20:"syntax-statement-depth",21:"syntax-expected-name",22:"syntax-expected",
  23:"syntax-expected-statement",24:"syntax-expected-statement",25:"syntax-expected-newline",
  26:"syntax-expected"
}
const tags = new Set()
const trace=[]
function capture(start,length) {
  trace.push(Buffer.from(data.subarray(start,start+length)))
}
while(offset<vectors.length) {
  const src=bytes(), depth=word(), end=word(), failure=bytes().toString()
  const tag=failure ? null : word(), expected=bytes(), span=[word(),word(),word(),word()]
  const label=src.toString()+" at depth "+depth
  assert(src.length<=1024)
  data.set(src,source.start)
  data.writeUInt32LE(src.length,source.descriptor+4)
  assert.equal(api.laser_cs_lex(source.descriptor,1,1,87,0,raw.descriptor,tokens.descriptor,
    errors.descriptor,text.descriptor,stack.descriptor,result),0)
  assert.equal(data.readUInt32LE(result),0)
  assert.equal(data.readUInt32LE(result+16),0)
  const count=data.readUInt32LE(result+12)
  data.fill(0,state.start,state.start+96)
  data.writeUInt32LE(count,state.start+4)
  data.writeUInt32LE(1,state.start+28)
  data.writeUInt32LE(depth,state.start+32)
  if (failure) {
    // Refuse the short message before publishing the cursor or lengths.
    const before=Buffer.from(data.subarray(state.start,state.start+96))
    data.writeUInt32LE(expected.length-1,msg.descriptor+4)
    assert.equal(api.laser_cs_p_action_line(...args,result),0)
    assert.equal(data.readUInt32LE(result),100,label)
    assert(data.subarray(state.start,state.start+96).equals(before),label)
    data.writeUInt32LE(2048,msg.descriptor+4)
  }
  assert.equal(api.laser_cs_p_action_line(...args,result),0)
  const code=data.readUInt32LE(result), id=data.readUInt32LE(result+4)
  // Preserve the actual initialized prefixes for a second run through
  // the generated native bindings. Exclude all uncommitted scratch.
  const header=Buffer.alloc(8)
  header.writeUInt32LE(src.length)
  header.writeUInt32LE(depth,4)
  trace.push(header,src)
  capture(result,8)
  capture(state.start,96)
  capture(rows.start,16*state.word(16))
  capture(cells.start,8*state.word(17))
  capture(ranges.start,8*state.word(18))
  capture(kinds.start,state.word(18))
  capture(edges.start,4*state.word(19))
  capture(buf.start,state.word(20))
  capture(side.start,16*state.word(9))
  capture(events.start,16*state.word(7))
  capture(msg.start,state.word(14))
  capture(maps.start,16*state.word(21))
  if (tag===7 || tag===8) {
    assert.deepEqual([code,id,state.word(0),state.word(8)],[201,tag,0,depth+1],label)
    requests++
    continue
  }
  assert.deepEqual([state.word(0),state.word(8)],[end,depth],label)
  if (failure) {
    assert.equal(failures[code],failure,label)
    assert(data.subarray(msg.start,msg.start+state.word(14)).equals(expected),label)
    assert.deepEqual([10,11,12,13].map(state.word),span,label)
    refused++
    continue
  }
  assert.equal(code,0,label)
  assert(id<state.word(16))
  assert.deepEqual([rows.word(4*id),rows.word(4*id+1)],[51,tag],label)
  const first=rows.word(4*id+2), last=rows.word(4*id+3)
  assert(first<last && last<=state.word(17))
  const key=cells.word(2*first), site=cells.word(2*(last-1))
  assert(key<state.word(18) && site<state.word(16))
  assert.equal(rows.word(4*site),2)
  const at=rows.word(4*site+2)
  assert.deepEqual([0,1,2,3].map(i=>cells.word(2*(at+i))),span,label)
  const lo=ranges.word(2*key), hi=ranges.word(2*key+1)
  assert(lo<=hi && hi<=state.word(20))
  assert(data.subarray(buf.start+lo,buf.start+hi).equals(expected),label)
  tags.add(tag)
  success++
}
assert.equal(offset,vectors.length)
assert.deepEqual([...tags].sort(),[0,1,2,3,4,5,6])
assert.equal(requests,2)
assert.equal(success+refused+requests,115)
console.log(success,"Wasm statement rows,",refused,"refusals,",requests,"control requests")
if (process.argv[2]) fs.writeFileSync(process.argv[2],Buffer.concat(trace))
