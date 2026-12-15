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
  assert.equal(api.laser_cs_measure_edit_geometry(s,pair(6,addr,length),r,rows,slip,out),0)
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

// Compare heads directly with the Rust statement result. For a child
// failure, check that cancellation pops the depth without advancing.
const statements=fs.readFileSync("statements.bin")
let offsetStmt=0, heads=0, closes=0, headsRefused=0, cancelled=0
function stmtWord() {
  const x=statements.readUInt32LE(offsetStmt)
  offsetStmt+=4
  return x
}
function stmtBytes() {
  const length=stmtWord()
  offsetStmt+=length
  return statements.subarray(offsetStmt-length,offsetStmt)
}
const stmtErrors=["syntax-statement-depth","syntax-expected-name","syntax-expected",
  "syntax-expected-statement","syntax-expected-statement"]
while(offsetStmt<statements.length) {
  const src=stmtBytes(), depth=stmtWord(), end=stmtWord(), error=stmtBytes().toString()
  const expected=error?null:stmtWord()
  const payload=stmtBytes(), span=[stmtWord(),stmtWord(),stmtWord(),stmtWord()]
  assert(src.length<=4096)
  mem.set(src,source)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,87,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,events,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  assert.equal(words[28],0)
  const count=words[27], length=words[29]
  const state=new Uint32Array(api.memory.buffer,events,4)
  const text=pair(1,order,length), meta=pair(2,events,4), msg=pair(3,addr,4096)
  assert.equal(api.laser_cs_p_statement(depth,0,pair(0,leaves,Math.min(count,5)*11),text,meta,msg,out),0)
  const tag=words[24], n=words[25]
  if(tag>=20) {
    assert.equal(stmtErrors[tag-20],error)
    assert.equal(state[0],end)
    assert.equal(state[2],depth)
    headsRefused++
  } else {
    assert.equal(state[2],depth+1)
    if(!error) assert.equal(tag,expected)
  }
  if(tag>=20 || !error) {
    const row=(tag>=20 || tag===0)?state[1]:0
    assert.deepEqual([...new Uint32Array(api.memory.buffer,leaves+44*row+4,4)],span)
    assert.equal(n,payload.length)
    assert(mem.subarray(addr,addr+n).equals(payload))
  }
  heads++
  if(tag>=20) continue
  const failed=error==="syntax-expected-name"
  if(failed) cancelled++
  else if(error) assert.equal(error,"syntax-expected-newline")
  // Single-token expressions, a simple source name and zero or
  // one numeric argument are the only child fixtures here.
  let stop=state[0]
  if(!failed) {
    if(tag===0 || tag===1) stop++
    if(tag===3) stop+=2
    if(tag===2 || tag===3) {
      if(mem.readUInt32LE(leaves+stop*44)===1) stop++
      stop++
    }
    if(tag===7 || tag===8) stop=end
  }
  const prev=Number(stop>0), start=stop-prev
  const window=pair(0,leaves+44*start,Math.min(count-start,prev+2)*11)
  assert.equal(api.laser_cs_p_statement_close(tag,depth+1,prev,Number(failed),window,text,meta,msg,out),0)
  assert.equal(words[24],failed?1:error?25:0)
  assert.equal(state[2],depth)
  if(failed) assert.equal(state[0],0)
  else {
    assert.equal(stop+state[0],end)
    if(error) {
      assert.equal(words[25],payload.length)
      assert(mem.subarray(addr,addr+words[25]).equals(payload))
    }
  }
  closes++
}
assert.equal(offsetStmt,statements.length)
assert.equal(heads,closes+headsRefused)
assert(cancelled>0)
console.log(heads,"Wasm statement requests,",closes,"closes,",cancelled,"cancelled")

const intervals=fs.readFileSync("intervals.bin")
let location=0, probes=0, emitted=0
function intervalWord() {
  const value=intervals.readUInt32LE(location)
  location+=4
  return value
}
while (location<intervals.length) {
  const size=intervalWord()
  assert(size<=8192)
  mem.set(intervals.subarray(location,location+size*4),raw)
  location+=size*4
  const ids=pair(0,raw,size)
  const count=intervalWord()
  for (let j=0;j<count;j++) {
    const start=intervalWord(), end=intervalWord(), mark=intervalWord(), seq=intervalWord()
    const left=intervalWord(), right=intervalWord(), kind=intervalWord()
    assert.equal(api.laser_cs_p_interval_mark(ids,start,out),0)
    assert.equal(words[24],mark)
    const row=new Uint32Array(api.memory.buffer,events,4)
    row.fill(91)
    assert.equal(api.laser_cs_p_interval_end(ids,end,mark,3,seq,pair(1,events,4),out),0)
    assert.equal(words[24],0)
    if (left===0xffffffff) {
      assert.equal(words[25],0)
      assert.deepEqual([...row],[91,91,91,91])
    } else {
      assert.equal(words[25],1)
      assert.deepEqual([...row],[left,right,kind,seq])
      emitted++
    }
    probes++
  }
}
console.log(probes,"Wasm interval probes,",emitted,"emitted")

// Exercise the suffix interface on lexer rows, including a nonzero
// start and an unrelated newline that belongs to the enclosing block.
const suffixes=[
  ["elif x",1,true,31,3,2,2],
  ["elif x",64,false,20,2,2,64,"statements nest more than 64 levels deep"],
  ["else:\n  x=1",3,false,32,5,2,3],
  ["else\n  x=1",3,true,32,4,2,3],
  ["/- else if x",1,true,33,4,2,1],
  ["/- else:",1,true,34,4,2,1],
  ["/- else:",2,false,0,1,1,2],
  ["end",2,false,0,1,1,2],
  ["else if x",1,true,35,3,3,1,"\x60else if\x60 was retired in Contract Slate v1 (LLP 1248): write \x60elif <cond>:\x60"],
  ["else when",1,true,36,3,3,1,"write \x60elif\x60"],
  ["else when",2,false,25,3,3,2,"expected end of line, found \x60when\x60"],
  ["else {",2,false,37,3,3,2,"braced \x60{ ... }\x60 blocks were retired in Contract Slate v1 (LLP 1248): write \x60else:\x60 with an indented block"]
]
for(const [line,depth,first,status,next,at,level,message=""] of suffixes) {
  const src=Buffer.from("x\n"+line)
  mem.set(src,source)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,93,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,events,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  assert.equal(words[28],0)
  const rows=pair(0,leaves,words[27]*11), text=pair(1,order,words[29])
  const state=pair(2,events,3)
  if (message.length) {
    mem.writeUInt32LE(99,events)
    assert.equal(api.laser_cs_p_if_suffix(1,depth,+first,rows,text,state,pair(3,addr,message.length-1),out),0)
    assert.equal(words[24],0xffffffff)
    assert.equal(mem.readUInt32LE(events),99)
  }
  assert.equal(api.laser_cs_p_if_suffix(1,depth,+first,rows,text,state,pair(3,addr,4096),out),0)
  assert.deepEqual([words[24],mem.readUInt32LE(events),mem.readUInt32LE(events+4),mem.readUInt32LE(events+8)],
                   [status,next,at,level],line)
  assert.equal(mem.subarray(addr,addr+words[25]).toString(),message)
}
console.log(suffixes.length,"Wasm conditional suffixes matched")

// Two adjacent newlines, a dedent, a semicolon, a newline and EOF.
// Test the ABI without scanner coalescing of blank lines.
const lineTags=[6,6,8,5,6,9]
for(const [i,tag] of lineTags.entries()) {
  mem.fill(0,leaves+i*44,leaves+(i+1)*44)
  mem.writeUInt32LE(tag,leaves+i*44)
}
mem.writeUInt32LE(1,leaves+3*44+28)
mem[order]=59
const lineRows=pair(0,leaves,66), lineText=pair(1,order,1)
const probesLine=[
  [0,0,0,2],[0,2,0,2],[0,4,0,5],[1,0,0,3],[1,3,1,3],[1,4,0,5],
  [2,0,0,1],[2,5,0,5],[3,3,0,4],[3,4,0,5],[3,5,0,5],
  [4,0,0xffffffff,0],[0,6,0xffffffff,0]
]
for(const [mode,start,code,at] of probesLine) {
  assert.equal(api.laser_cs_p_line(mode,start,lineRows,lineText,pair(2,addr,192),out),0)
  assert.deepEqual([words[24],words[25]],[code,at])
}
assert.equal(api.laser_cs_p_line(2,3,lineRows,lineText,pair(2,addr,192),out),0)
assert.equal(words[24],11)
assert.equal(mem.subarray(addr,addr+words[25]).toString(),"expected end of line, found \x60;\x60")
const binderIds=[0,1,9,10,99,100,10000,2147483648,4294967294]
for(const seq of binderIds) {
  const name="__opt_"+seq
  mem.writeUInt32LE(seq,events)
  assert.equal(api.laser_cs_p_option_binder(pair(0,events,1),pair(1,addr,name.length-1),out),0)
  assert.equal(words[24],0xffffffff)
  assert.equal(mem.readUInt32LE(events),seq)
  assert.equal(api.laser_cs_p_option_binder(pair(0,events,1),pair(1,addr,name.length),out),0)
  assert.equal(words[24],name.length)
  assert.equal(mem.readUInt32LE(events),seq+1)
  assert.equal(mem.subarray(addr,addr+words[24]).toString(),name)
}
console.log(probesLine.length+1,"Wasm line operations,",binderIds.length,"binder sequences matched")

let comparisons=0, positions=0
const expectations=fs.readFileSync("expected.bin")
let atExpect=0, compared=0, shortExpect=0
function nextExpectation() {
  const x=expectations.readUInt32LE(atExpect)
  atExpect+=4
  return x
}
function expectedBytes() {
  const count=nextExpectation()
  atExpect+=count
  return expectations.subarray(atExpect-count,atExpect)
}
while(atExpect<expectations.length) {
  const src=expectedBytes(), mode=nextExpectation(), end=nextExpectation()
  const id=expectedBytes().toString(), expected=expectedBytes()
  if(mode<1 || mode>5) continue
  const keyword=Buffer.from(["",":","from","some","none",""][mode])
  mem.set(src,source)
  mem.set(keyword,events)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,0,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  assert.equal(words[28],0)
  const rows=pair(0,leaves,11*words[27]), bytes=pair(1,order,words[29])
  const count=words[27]
  for(let i=0;i<count+2;i++) {
    assert.equal(api.laser_cs_p_position(i,count,out),0)
    assert.deepEqual([words[24],words[25]],[Math.min(i,count-1),i<count-1?i+1:i])
    assert.equal(api.laser_cs_p_lookahead(i,count,out),0)
    assert.equal(words[24],Math.min(i+1,count-1))
    positions++
  }
  if(mode===1 || mode===2) {
    assert.equal(api.laser_cs_p_word(mode===1?2:0,0,rows,bytes,pair(2,events,keyword.length),out),0)
    assert.deepEqual([words[24],words[25]],[+!id,mode===1?end:0])
    comparisons++
  }
  const request=[0,0,1,2,2,3][mode]
  if(expected.length) {
    assert.equal(api.laser_cs_p_consume(request,0,rows,bytes,pair(2,events,keyword.length),pair(3,addr,expected.length-1),out),0)
    assert.equal(words[24],0xffffffff)
    shortExpect++
  }
  assert.equal(api.laser_cs_p_consume(request,0,rows,bytes,pair(2,events,keyword.length),pair(3,addr,expected.length),out),0)
  if(id) {
    assert.equal(end,0)
    assert.equal(({8:"syntax-expected",9:"syntax-expected-name",10:"syntax-expected-name"})[words[24]],id)
    assert.equal(words[25],expected.length)
    assert(mem.subarray(addr,addr+words[25]).equals(expected))
  } else assert.deepEqual([words[24],words[25]],[0,end])
  compared++
}
assert.equal(atExpect,expectations.length)
console.log(comparisons,"Wasm word probes,",positions,"positions matched")
console.log(compared,"Wasm token expectations,",shortExpect,"short loans matched")

const nameCases=fs.readFileSync("names.bin")
let atName=0, matchedNames=0, shortNames=0
function nameU32() {
  const x=nameCases.readUInt32LE(atName)
  atName+=4
  return x
}
function nameBytes() {
  const n=nameU32()
  atName+=n
  return nameCases.subarray(atName-n,atName)
}
function argName(i,s) {
  const p=events+32*i
  mem.write(s,p)
  return pair(i,p,s.length)
}
while(atName<nameCases.length) {
  const src=nameBytes(), mode=nameU32(), end=nameU32(), expected=nameBytes().toString()
  mem.set(src,source)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,0,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  assert.equal(words[28],0)
  const rows=pair(0,leaves,11*words[27]), bytes=pair(1,order,words[29])
  const w=argName(2,[3,7,9].includes(mode)?"derive":"state")
  const name=argName(3,"count"), form=argName(4,mode===2?":":mode===4?"as none":"as")
  let actual="", posName=0
  if(mode<2) {
    const key=argName(2,mode?"interval":"timer")
    const size=Buffer.byteLength(expected)
    assert.equal(api.laser_cs_timer_hint(key,rows,bytes,pair(5,addr,size-1),out),0)
    assert.equal(words[24],0xffffffff)
    shortNames++
    assert.equal(api.laser_cs_timer_hint(key,rows,bytes,pair(5,addr,size),out),0)
    actual=mem.subarray(addr,addr+words[24]).toString()
  } else {
    const request=mode<6?2:mode<8?3:mode===10?5:mode-8
    if(mode===8) {
      assert.equal(api.laser_cs_p_line(0,1,rows,bytes,pair(5,addr,512),out),0)
      assert.equal(words[24],0)
      posName=words[25]
    } else if(mode===9) posName=1
    const policy=n=>api.laser_cs_p_name_policy(request,posName,rows,bytes,w,name,form,pair(5,addr,n),out)
    if(expected && mode!==6 && mode!==10) {
      assert.equal(policy(Buffer.byteLength(expected)-1),0)
      assert.equal(words[24],0xffffffff)
      shortNames++
    }
    assert.equal(policy(512),0)
    if(mode===10) {
      assert.deepEqual([words[24],words[25]],[0,expected?2:0])
      if(expected) {
        const size=Buffer.byteLength(expected.split(" ")[0])
        const state=pair(6,stack,2)
        mem.writeBigUInt64LE(123n,stack)
        assert.equal(api.laser_cs_p_read_key(0,0,rows,bytes,state,pair(5,addr,size-1),out),0)
        assert.equal(words[24],6)
        assert.equal(mem.readBigUInt64LE(stack),123n)
        shortNames++
        assert.equal(api.laser_cs_p_read_key(0,0,rows,bytes,state,pair(5,addr,size),out),0)
        assert.equal(words[24],0)
        posName=mem.readUInt32LE(stack)
        actual=mem.subarray(addr,addr+words[25]).toString()+" "+mem.readUInt32LE(stack+4)
      }
    } else if(words[24]===0) {
      posName=words[25]
      if(mode===6 && posName===1) actual="persist"
    } else {
      assert.equal(words[24],[0,0,8,11,11,11,0,17,1,2][mode])
      actual=mem.subarray(addr,addr+words[25]).toString()
    }
  }
  assert.equal(posName,end)
  assert.equal(actual,expected)
  matchedNames++
}
assert.equal(atName,nameCases.length)
assert.equal(api.laser_cs_p_named_row(18,9,3,7,pair(0,stack,4),out),0)
assert.deepEqual([words[24],words[25]],[0,11])
assert.deepEqual([...new BigUint64Array(mem.buffer,stack,4)],[9n,3n,7n,19n])
console.log(matchedNames,"Wasm name cases,",shortNames,"short loans matched")

function repairCases(file,check) {
  const cases=fs.readFileSync(file+".bin")
  let at=0, matched=0
  function u32() {
    const n=cases.readUInt32LE(at)
    at+=4
    return n
  }
  function bytes() {
    const size=u32()
    at+=size
    return cases.subarray(at-size,at)
  }
  const span=()=>[u32(),u32(),u32(),u32()]
  while(at<cases.length) {
    check(u32,bytes,span)
    matched++
  }
  assert.equal(at,cases.length)
  return matched
}
const offsets=new Uint32Array(mem.buffer,events,5)
let numbers=0
const spelling=repairCases("digits",(u32,bytes,span)=>{
  const src=bytes(), count=u32()
  mem.set(src,source)
  offsets.fill(0)
  for(let i=0;i<count;i++) {
    const start=span(), expected=bytes(), lines=u32()
    function lookup(n) {
      assert.equal(api.laser_cs_p_source_text(0,pair(0,source,src.length),...start,0,0,
        pair(1,stack,n),pair(2,events,5),pair(3,addr,0),out),0)
    }
    if(i===0) {
      lookup(2*lines-1)
      assert.equal(words[24],3)
      assert.equal(offsets[0],0)
    }
    lookup(2*lines)
    assert.deepEqual([words[24],words[25],offsets[0]],[0,expected.length,lines])
    assert(src.subarray(offsets[1],offsets[2]).equals(expected))
    numbers++
  }
})
const marginCases=repairCases("margins",(u32,bytes,span)=>{
  const src=bytes(), start=span(), end=span(), expected=span(), contents=bytes()
  mem.set(src,source)
  offsets.fill(0)
  function request(n) {
    assert.equal(api.laser_cs_p_source_text(1,pair(0,source,src.length),...start,end[0],end[2],
      pair(1,stack,8192),pair(2,events,5),pair(3,addr,n),out),0)
  }
  request(contents.length-1)
  assert.equal(words[24],6)
  assert(offsets[0]>0)
  assert.deepEqual([...offsets.slice(1)],[0,0,0,0])
  request(contents.length)
  assert.deepEqual([words[24],words[25]],[0,contents.length])
  assert.deepEqual([...offsets.slice(1)],expected)
  assert(mem.subarray(addr,addr+contents.length).equals(contents))
})
const retirements=repairCases("retired",(u32,bytes,span)=>{
  const replacement=bytes(), expected=bytes()
  mem.set(replacement,source)
  offsets.fill(0)
  function request(n) {
    assert.equal(api.laser_cs_p_view_plan(14,17,pair(0,source,replacement.length),
      pair(1,events,1),pair(2,events+4,3),pair(3,addr,n),out),0)
  }
  request(expected.length-1)
  assert.equal(words[24],6)
  assert.deepEqual([...offsets],[0,0,0,0,0])
  request(expected.length)
  assert.deepEqual([...offsets],[14,14,14,17,0])
  for(let i=0;i<3;i++) assert.deepEqual(span(),[1,1,5,0])
  assert(bytes().equals(replacement))
  assert.deepEqual([words[24],words[25]],[0,expected.length])
  assert(mem.subarray(addr,addr+expected.length).equals(expected))
})
const methodCases=repairCases("methods",(u32,bytes,span)=>{
  const src=bytes(), name=bytes(), count=u32(), want=u32()
  mem.set(src,source)
  mem.set(name,events)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,0,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  assert.equal(words[28],0)
  let stop=words[27]
  const rows=new Uint32Array(mem.buffer,leaves,11*stop)
  while(stop && rows[(stop-1)*11]>=6) stop--
  const tokens=pair(0,leaves,rows.length), text=pair(1,order,words[29])
  const plan=n=>api.laser_cs_p_method_plan(0,stop,count,tokens,text,
    pair(2,events,name.length),pair(3,stack,n),pair(4,addr,name.length+4),out)
  if(want) {
    assert.equal(plan(want*3-1),0)
    assert.equal(words[24],4)
  }
  assert.equal(plan(want*3),0)
  assert.deepEqual([words[24],words[25]],[0,want])
  const edits=new Uint32Array(mem.buffer,stack,3*want)
  for(let j=0;j<want;j++) {
    const id=edits[3*j], lo=edits[3*j+1], hi=edits[3*j+2]
    const token=[...rows.slice(id*11+1,id*11+5)]
    assert.deepEqual(token,span())
    assert.deepEqual(token,span())
    assert(mem.subarray(addr+lo,addr+hi).equals(bytes()))
  }
})
console.log(spelling,"Wasm spelling cases,",numbers,"numbers,",marginCases,
  "margins,",retirements,"retired views,",methodCases,"method edits matched")
const edited=repairCases("edited",(u32,bytes,span)=>{
  const length=u32(), stream=new Uint32Array(mem.buffer,leaves,length)
  for(let i=0;i<length;i++) stream[i]=u32()
  const text=bytes(), offset=BigInt(u32())+(BigInt(u32())<<32n)
  const expected=span(), payload=bytes()
  mem.set(text,source)
  offsets.fill(42)
  function request(limit,n) {
    assert.equal(api.laser_cs_cst_query(pair(0,leaves,length),pair(1,source,text.length),offset,
      pair(2,stack,limit),pair(3,events,4),pair(4,addr,n),out),0)
  }
  request(0,payload.length)
  assert.equal(words[24],3)
  assert.deepEqual([...offsets.slice(0,4)],[42,42,42,42])
  if(payload.length) {
    request(64,payload.length-1)
    assert.equal(words[24],6)
    assert.deepEqual([...offsets.slice(0,4)],[42,42,42,42])
  }
  request(64,payload.length)
  assert.deepEqual([words[24],words[25]],[0,payload.length])
  assert.deepEqual([...offsets.slice(0,4)],expected)
  assert(mem.subarray(addr,addr+payload.length).equals(payload))
})
console.log(edited,"Wasm public CST queries matched")

let shortBodies=0, disabledItems=0
const bodies=repairCases("blocks",(u32,bytes)=>{
  const src=bytes(), required=u32(), want=u32(), cursor=u32(), binders=u32()
  const count=u32(), recorded=u32()
  const handles=Array.from({length:count},u32)
  const expectedEvents=Array.from({length:recorded*4},u32)
  const expectedMessage=bytes()
  mem.set(src,source)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,0,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  assert.equal(words[28],0)
  const rows=pair(0,leaves,11*words[27]), text=pair(1,order,words[29])
  const state=new Uint32Array(mem.buffer,events,7)
  const kept=new Uint32Array(mem.buffer,stack,32)
  const intervals=new Uint32Array(mem.buffer,nodes,8)
  state.fill(0)
  const seen=[]
  let position=1, child=0xffffffff, status, seq=0, attempts=0
  const body=n=>api.laser_cs_p_body_step(position,child,seen.length/4,required,rows,text,
    argName(2,"body"),pair(3,events,7),pair(4,stack,32),pair(5,nodes,8),pair(6,addr,n),out)
  while(true) {
    assert(attempts++<64)
    const old=[...state]
    assert.equal(body(0),0)
    if(words[24]===0xffffffff) {
      assert.deepEqual([...state],old)
      assert(expectedMessage.length>0)
      assert.equal(body(expectedMessage.length-1),0)
      assert.equal(words[24],0xffffffff)
      assert.deepEqual([...state],old)
      assert.equal(body(expectedMessage.length),0)
      shortBodies++
    }
    status=words[24]
    position=state[5]
    seen.push(...intervals.slice(0,4*state[6]))
    if(status===0) {
      assert.equal(words[25],position)
      assert.deepEqual([...kept.slice(0,state[1])],handles)
      break
    }
    if(status!==1 && status!==2) {
      assert(mem.subarray(addr,addr+words[25]).equals(expectedMessage))
      break
    }
    if(status===1) seq++
    else disabledItems++
    child=position
    assert.equal(api.laser_cs_p_consume(3,position,rows,text,pair(2,events+96,0),pair(3,addr,512),out),0)
    status=words[24]
    if(status) break
    position=words[25]
    assert.equal(api.laser_cs_p_line(3,position,rows,text,pair(2,addr,512),out),0)
    status=words[24]
    if(status) break
    position=words[25]
  }
  assert.deepEqual([status,position,seq],[want,cursor,binders],src.toString())
  assert.deepEqual(seen,expectedEvents,src.toString())
})
console.log(bodies,"Wasm block requests,",shortBodies,"short loans,",disabledItems,"discarded items matched")

let chains=0
const branches=repairCases("branches",(u32,bytes)=>{
  bytes()
  u32(); u32(); u32()
  if(bytes().length) {
    bytes()
    for(let i=0;i<4;i++) u32()
    return
  }
  const n=u32(), arms=pair(0,leaves,n*3)
  const expected=[]
  let tail
  for(let i=0;i<n;i++) {
    const keyword=u32(), body=u32(), last=u32()
    assert.equal(api.laser_cs_p_if_then(keyword,keyword+1,body,i,arms,out),0)
    assert.deepEqual([words[24],words[25]],[0,i+1])
    if(i===n-1) tail=last
    else assert.equal(last,0)
    expected.unshift([keyword+1,body,keyword])
  }
  const fields=new BigUint64Array(mem.buffer,events,4*n)
  fields.fill(999n)
  assert.equal(api.laser_cs_p_if_chain(arms,tail,pair(1,events,n*4-1),out),0)
  assert.equal(words[24],0xffffffff)
  assert(fields.every(x=>x===999n))
  assert.equal(api.laser_cs_p_if_chain(arms,tail,pair(1,events,n*4),out),0)
  assert.deepEqual([words[24],words[25]],[7,n])
  assert.deepEqual([...fields].map(Number),expected.flatMap(([cond,body,head],i)=>[cond,body,tail+i,head]))
  chains++
})
console.log(branches,"Wasm branch vectors,",chains,"completed chains matched")

let isolated=0
for(let level=1;level<=64;level++) {
  const active=new Uint32Array(mem.buffer,leaves,10)
  const saved=new Uint32Array(mem.buffer,stack,10)
  const next=new Uint32Array(mem.buffer,events,10)
  for(let i=0;i<10;i++) saved[i]=active[i]=i+level
  if(level%2===0) saved[5]=active[5]=0xffffffff
  const side=(a,b,c)=>api.laser_cs_p_side_frame(pair(0,leaves,a),pair(1,stack,b),pair(2,events,c),out)
  for(const [a,b,c] of [[9,0,10],[10,9,10],[10,0,9],[10,10,9]]) {
    next.fill(23)
    assert.equal(side(a,b,c),0)
    assert.equal(mem[out],0)
    assert(next.every(n=>n===23))
  }
  assert.equal(side(10,0,10),0)
  assert.equal(mem[out],1)
  assert.deepEqual([...next],[0,0,0,0,0,0xffffffff,0,0,0,level+9])
  for(let i=0;i<10;i++) active[i]=level+i+1000
  assert.equal(side(10,10,10),0)
  assert.equal(mem[out],1)
  assert.deepEqual([...next],[...saved])
  assert.equal(api.laser_cs_p_if_return(64,level,out),0)
  assert.equal(words[24],level)
  isolated++
}
console.log(isolated,"Wasm discard frames and depth restorations matched")
let modes=0
for(const word of ["","optio","option","optional","Option","αoption","option<text>","opt ion","x Option?","xoption"]) {
  const b=Buffer.from(word)
  mem.set(b,source)
  assert.equal(api.laser_cs_p_optional_pass(pair(0,source,b.length),out),0)
  assert.equal(mem[out],+word.includes("option"))
}
for(const lexed of [0,1,7]) for(const file of [0,4,0xffffffff]) for(const margins of [0,1,13]) {
  assert.equal(api.laser_cs_p_recovery_result(lexed,file,margins,out),0)
  assert.deepEqual([words[24],words[25]],[+(lexed!==0),file===0xffffffff?0:margins])
  modes++
}
let boundaries=0
for(let n=0;n<10;n++) for(let start=0;start<=n;start++) for(let after=-1;after<=n;after++) {
  const expected=start+2>=n ? 0xffffffff : after===-1 ? start+2 :
    after<=start+2 || after>=n ? 0xffffffff : after-1
  assert.equal(api.laser_cs_p_attribute_boundary(start,n,after,out),0)
  assert.equal(words[24],expected)
  boundaries++
}
console.log(modes,"Wasm recovery outcomes,",boundaries,"attribute boundaries matched")

let shortCalls=0, completedArgs=0
const calls=repairCases("args",(u32,bytes,span)=>{
  const src=bytes(), cursor=u32(), depth=u32(), ranges=u32()
  for(let i=0;i<ranges;i++) { span(); span() }
  const expected=u32()
  mem.set(src,source)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,0,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  assert.equal(words[28],0)
  const rows=pair(0,leaves,11*words[27]), text=pair(1,order,words[29])
  const state=new Uint32Array(mem.buffer,events,5)
  const kept=new Uint32Array(mem.buffer,stack,32)
  const tokens=new Uint32Array(mem.buffer,leaves,11*words[27])
  const tokenSpan=i=>[...tokens.slice(i*11+1,i*11+5)]
  state.fill(0)
  let position=1, child=0xffffffff, last=0, status, message
  const args=[]
  const run=n=>api.laser_cs_p_call_step(position,last,child,rows,text,
    pair(2,events,5),pair(3,stack,32),pair(4,addr,n),out)
  for(let round=0;round<30;round++) {
    const start=position, old=[...state]
    assert.equal(run(0),0)
    if(words[24]===0xffffffff) {
      assert.deepEqual([...state],old)
      assert.equal(run(1024),0)
      shortCalls++
    }
    status=words[24]
    position=state[2]
    last=state[3]
    message=Buffer.from(mem.subarray(addr,addr+words[25]))
    if(status!==0) break
    if(child!==0xffffffff) { child=0xffffffff; continue }
    assert.equal(state[4],message.length ? start : 0xffffffff)
    assert.equal(tokens[position*11],1)
    child=args.length
    args.push([tokenSpan(start),message])
    position++
    last=message.length ? 2 : 1
  }
  assert.deepEqual([status===26?0:status,position,last],[expected,cursor,depth],src.toString())
  if(expected) {
    assert.deepEqual(tokenSpan(position),span())
    assert(message.equals(bytes()))
  } else {
    const n=u32()
    assert.equal(state[0],n)
    for(let i=0;i<n;i++) {
      const [at,name]=args[kept[i]]
      u32()
      assert.deepEqual(at,span())
      assert(name.equals(bytes()))
      u32(); u32()
      completedArgs++
    }
  }
})
console.log(calls,"Wasm argument lists,",completedArgs,"arguments,",shortCalls,"short loans matched")

{
  const bits = new Uint32Array(api.memory.buffer, raw, 2)
  let folds=0, probes=0, short=0
  for(const n of [0,-0,1.25,-8,1e300,Number.MIN_VALUE]) {
    for(const neg of [0,1]) for(const num of [0,1]) for(const line of [4,5]) {
      mem.writeDoubleLE(n,raw)
      assert.equal(api.laser_cs_p_attr_fold(neg,num,4,5,line,9,pair(0,raw,2),out),0)
      const fold=neg&num
      assert.equal(mem.readUInt32LE(out),fold)
      assert.equal(mem.readUInt32LE(out+4),fold && line===4 ? 9 : 5)
      assert(Object.is(mem.readDoubleLE(raw), fold ? -n : n))
      folds++
    }
  }
  for(const [n,str] of [[0,"0"],[-0,"-0"],[-0.5,"-0.5"],[1e300,"1"+"0".repeat(300)],[1.1,"1.1"]]) {
    for(const [kind,line,col] of [[0,4,9],[0,4,10],[0,5,9],[5,4,9]]) {
      const row=new Uint32Array(api.memory.buffer,stack,11)
      row.set([kind,line,col,col+2,1,0,1,3,0,0,0])
      mem.writeDoubleLE(n,raw)
      mem.write("top",source)
      mem.write("xpx",source+4)
      mem.writeUInt32LE(99,addr)
      const run=length=>api.laser_cs_p_attr_unit(pair(0,source,3),bits[0],bits[1],4,9,
        pair(1,stack,11),pair(2,source+4,3),pair(3,addr,1),pair(4,leaves,length),out)
      const refuse=kind===0 && line===4 && col===9
      const msg=refuse ? "\x60top="+str+"px\x60 needs quotes: a value with a unit is a string, \x60top=\""+str+"px\"\x60 (a bare number is pixels)" : ""
      if(refuse) {
        assert.equal(run(msg.length-1),0)
        assert.equal(mem.readUInt32LE(out),6)
        assert.equal(mem.readUInt32LE(addr),99)
        short++
      }
      assert.equal(run(msg.length),0)
      assert.equal(mem.readUInt32LE(out),0)
      assert.equal(mem.readUInt32LE(out+4),msg.length)
      assert.equal(mem.readUInt32LE(addr),refuse ? 11 : 99)
      assert.equal(mem.toString("utf8",leaves,leaves+msg.length),msg)
      probes++
    }
  }
  console.log(folds,"Wasm numeric folds,",probes,"unit checks,",short,"short loans matched")
}

let literalRows=0, literalShort=0
const literalCases=repairCases("literals",(u32,bytes,span)=>{
  const src=bytes(), context=bytes(), end=u32(), want=u32()
  mem.set(src,source)
  mem.set(context,source+1024)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,51,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  assert.equal(words[28],0)
  const rows=pair(0,leaves,11*words[27]), text=pair(1,order,words[29])
  const tokens=new Uint32Array(mem.buffer,leaves,11*words[27])
  const tokenSpan=i=>[...tokens.slice(i*11+1,i*11+5)]
  const state=new Uint32Array(mem.buffer,events,2)
  const child=new Uint32Array(mem.buffer,events+16,6)
  const attrs=new Uint32Array(mem.buffer,stack,32)
  let pos=0, count=0, status=0, diagnostic
  const step=(head,tag,cap,width)=>{
    assert.equal(api.laser_cs_p_literal_step(pos,head,tag,tag,count,pair(2,source+1024,context.length),
      rows,text,pair(3,events+16,6),pair(4,events,2),pair(5,stack,cap),pair(6,addr,width),out),0)
    return [words[24],words[25]]
  }
  while(pos<tokens.length/11) {
    const [request,head]=step(-1,0,32,2048)
    diagnostic=tokenSpan(pos)
    pos=state[0]
    if(request===27) break
    if(request!==0) { status=request; break }
    const off=11*pos, kind=tokens[off]
    const word=mem.toString("utf8",order+tokens[off+6],order+tokens[off+7])
    const tag=kind===1 ? 0 : kind===3 ? 1 : word==="true" || word==="false" ? 3 : word==="none" ? 4 : 7
    const at=tokenSpan(pos)
    child.set([tokens[off+8],tokens[off+9],...at])
    pos++
    state.set([92,93])
    assert.equal(step(head,tag,count*3,0)[0],0xffffffff)
    assert.deepEqual([...state],[92,93])
    literalShort++
    const [code,size]=step(head,tag,32,2048)
    assert.equal(pos,state[0])
    if(code!==0) {
      status=code
      if(code===31) diagnostic=[at[0],at[1],state[1],at[3]]
      break
    }
    assert.equal(size,++count)
    literalRows++
  }
  assert.equal(pos,end)
  assert.equal(status,want)
  if(status===0) {
    assert.equal(count,u32())
    for(let i=0;i<3*count;i++) assert.equal(attrs[i],u32())
  } else {
    assert.deepEqual(diagnostic,span())
    assert(mem.subarray(addr,addr+words[25]).equals(bytes()))
  }
})
console.log(literalCases,"Wasm literal lines,",literalRows,"rows,",literalShort,"short loans matched")

{
  let nexts=0,names=0,short=0
  for(const [sample,kind,name,pos] of [
    ["web.x=1",1,"web.x",4],["apple.width=3",1,"apple.width",4],["web.a.b=1",0,"",0],
    ["width=2",1,"width",2],["autofocus=true",1,"autofocus",2],["autofocus",2,"autofocus",1],
    ["x",0,"",0],["2",0,"",0],["\"hi\"",0,"",0],["{",3,"",0],[":",3,"",0],["",3,"",0],
  ]) {
    mem.write(sample,source)
    assert.equal(api.laser_cs_lex(pair(0,source,sample.length),1,1,51,0,
      pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
      pair(4,order,65536),pair(5,stack,8192),out),0)
    assert.equal(words[24],0)
    const rows=pair(0,leaves,11*words[27]), text=pair(1,order,words[29])
    const state=new Uint32Array(mem.buffer,events,2)
    for(const mode of [0,1,2]) {
      state.set([98,99])
      const run=cap=>api.laser_cs_p_element_next(mode,0,rows,text,pair(2,events,2),pair(3,addr,cap),out)
      const want=mode===2 ? Number(kind===1) : mode===1 && kind===0 ? 4 : kind
      if(mode!==2 && (name.length || want===4)) {
        assert.equal(run(0),0)
        assert.equal(words[24],0xffffffff)
        assert.deepEqual([...state],[98,99])
        short++
      }
      assert.equal(run(1024),0)
      assert.equal(words[24],want,sample)
      const msg=mem.toString("utf8",addr,addr+words[25])
      if(mode===2) assert.deepEqual([...state],[98,99])
      else {
        assert.equal(state[0],pos)
        if(want===4) assert(msg.startsWith("a continued attribute line holds "))
        else assert.equal(msg,name)
        if(want===1 || want===2) assert.equal(state[1],name.length+1)
      }
      nexts++
    }
  }
  for(const key of ["style","margin","margin-top","margin-bottom","autofocus","margin-left","web.width"]) {
    for(const quoted of [0,1]) for(const duplicate of [0,1]) {
      const bare=Number(key==="autofocus")
      const canonical=key==="style" && !quoted ? "@style-list" : key
      const prior=duplicate ? canonical : "other"
      const status=duplicate*2+Number(["margin","margin-top","margin-bottom"].includes(key))
      const expected=duplicate ? "attribute \x60"+canonical+"\x60 appears twice"+(bare ? "" : " on the same element") : canonical
      mem.write(key,source)
      mem.write(prior,source+64)
      new Uint32Array(mem.buffer,events,2).set([0,prior.length])
      const run=n=>api.laser_cs_p_element_name(pair(0,source,key.length),quoted,bare,
        pair(1,events,2),pair(2,source+64,prior.length),pair(3,addr,n),out)
      assert.equal(run(expected.length-1),0)
      assert.equal(words[24],0xffffffff)
      short++
      assert.equal(run(expected.length),0)
      assert.equal(words[24],status)
      assert.equal(mem.toString("utf8",addr,addr+words[25]),expected)
      names++
    }
  }
  console.log(nexts,"Wasm element requests,",names,"names,",short,"short loans matched")
}

let importShort=0, importPairs=0
const importCases=repairCases("uses",(u32,bytes,span)=>{
  const src=bytes(), status=u32()
  mem.set(src,source)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,29,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  const rows=pair(0,leaves,11*words[27]), text=pair(1,order,words[29])
  const tokens=new Uint32Array(mem.buffer,leaves,11*words[27])
  const tokenSpan=i=>[...tokens.slice(i*11+1,i*11+5)]
  const word=i=>mem.subarray(order+tokens[i*11+6],order+tokens[i*11+7])
  const state=new Uint32Array(mem.buffer,events,3)
  const decl=new Uint32Array(mem.buffer,stack,32)
  const run=(n,m)=>api.laser_cs_p_import_line(0,-1,rows,text,pair(2,events,3),
    pair(3,stack,n),pair(4,addr,m),out)
  state.set([91,92,93])
  assert.equal(run(0,0),0)
  assert.equal(words[24],0xffffffff)
  assert.deepEqual([...state],[91,92,93])
  importShort++
  assert.equal(run(32,1024),0)
  assert.equal(words[24],status)
  assert.equal(state[2],state[0]>1 ? 1 : 0xffffffff)
  if(status!==0) {
    assert.deepEqual(tokenSpan(state[1]),span())
    assert(words[25]>0)
    return
  }
  assert.deepEqual(tokenSpan(decl[0]),span())
  assert(word(decl[1]).equals(bytes()))
  const count=u32()
  assert.equal(decl[2],count)
  assert.equal(words[25],count)
  for(let i=0;i<count;i++) {
    const name=decl[3+i*2], alias=decl[4+i*2]
    assert.deepEqual(tokenSpan(name),span())
    assert(word(name).equals(bytes()))
    const expected=bytes()
    if(alias===0xffffffff) assert.equal(expected.length,0)
    else assert(word(alias).equals(expected))
    importPairs++
  }
})
console.log(importCases,"Wasm import lines,",importPairs,"names,",importShort,"short loans matched")

{
  const sample="use A as B from x\ncomponent X\n"
  mem.write(sample,source)
  assert.equal(api.laser_cs_lex(pair(0,source,sample.length),1,1,7,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  assert.equal(words[27],11)
  const rows=pair(0,leaves,11*words[27]), text=pair(1,order,words[29])
  const state=new Uint32Array(mem.buffer,events,3)
  const names=new Uint32Array(mem.buffer,stack,4)
  let cases=0, short=0
  for(const [start,pos,end,hidden] of [[0,5,7,[0,1,0,3]],[7,7,10,[7,8]],[7,8,10,[7,8]],[10,10,10,[]]]) {
    for(const first of [0,1]) for(const empty of [0,1]) for(const recover of [0,1]) {
      for(const failed of [0,1]) for(const previous of [0,16,17,18,19]) {
        const run=cap=>api.laser_cs_p_decl_result(start,pos,failed,recover,previous,2,empty,first,
          rows,text,pair(2,events,3),pair(3,stack,cap),out)
        const count=previous+2+failed
        const status=!failed && start===10 ? 24 : count>=20 || (failed && !recover) ? 23 : 0
        const skip=failed && !status
        if(skip && hidden.length) {
          state.set([91,92,93])
          assert.equal(run(hidden.length-1),0)
          assert.equal(words[24],0xffffffff)
          assert.deepEqual([...state],[91,92,93])
          short++
        }
        assert.equal(run(4),0)
        assert.deepEqual([words[24],words[25]],[status,count])
        assert.deepEqual([...state],[skip ? end : pos,skip ? hidden.length/2 : 0,Number(first || (skip && empty && start===7))])
        if(skip) assert.deepEqual([...names.slice(0,hidden.length)],hidden)
        cases++
      }
    }
  }
  console.log(cases,"Wasm declaration completions,",short,"short loans matched")
}

let planMessages=0, planShort=0
const planCases=repairCases("resolve",(u32,bytes)=>{
  const name=bytes(), flags=u32(), mode=u32(), edits=u32(), message=bytes()
  mem.set(name,source)
  mem[source+name.length]=88
  const keys=new Uint32Array(mem.buffer,events,4)
  keys.set([0,name.length+Number(!(flags&1)),0,name.length+Number(!(flags&2))])
  new Uint32Array(mem.buffer,stack,5).set([0,name.length,(flags>>3)&1,11,13])
  const plan=new Uint32Array(mem.buffer,nodes,1)
  const ids=new Uint32Array(mem.buffer,order,2)
  const run=n=>api.laser_cs_p_call_plans(Number(!(flags&16)),(flags>>2)&1,
    pair(0,source,name.length+1),pair(1,events,2),pair(2,events+8,2),
    pair(3,stack,5),pair(4,nodes,1),pair(5,order,n),out)
  if(edits) {
    assert.equal(run(edits-1),0)
    assert.equal(words[25],0)
    assert.notEqual(words[24],0)
    planShort++
  }
  plan[0]=0xffffffff
  assert.equal(run(edits),0)
  assert.deepEqual([words[24],words[25],plan[0]],[0,edits,mode])
  if(edits) assert.deepEqual([...ids],[11,12])
  if(mode===2 || mode===4) {
    const report=n=>api.laser_cs_p_method_error(pair(0,source,name.length),mode,pair(1,addr,n),out)
    assert.equal(report(message.length-1),0)
    assert.equal(words[24],0xffffffff)
    planShort++
    assert.equal(report(message.length),0)
    assert.equal(words[24],message.length)
    assert(mem.subarray(addr,addr+message.length).equals(message))
    planMessages++
  }
})
console.log(planCases,"Wasm resolution plans,",planMessages,"diagnostics,",planShort,"short loans matched")
{
  const state=new Uint32Array(mem.buffer,events,2)
  function lex(sample) {
    mem.write(sample,source)
    assert.equal(api.laser_cs_lex(pair(0,source,sample.length),1,1,7,0,
      pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
      pair(4,order,65536),pair(5,stack,8192),out),0)
    assert.equal(words[24],0)
    return [pair(0,leaves,11*words[27]),pair(1,order,words[29])]
  }
  let heads=0, lines=0, short=0
  function check(run,status,value) {
    assert.equal(run(1024),0)
    assert.equal(words[24],status)
    if(!status) return assert.equal(words[25],value)
    const n=words[25]
    assert(n>0 && n<=1024)
    if(value) assert.equal(mem.toString("utf8",addr,addr+n),value)
    state.set([91,92])
    assert.equal(run(n-1),0)
    assert.equal(words[24],0xffffffff)
    assert.deepEqual([...state],[91,92])
    short++
    assert.equal(run(n),0)
    assert.deepEqual([...words.slice(24,26)],[status,n])
  }
  function head(sample,status,value,routes=0) {
    const [rows,text]=lex(sample)
    check(cap=>api.laser_cs_p_decl_head(0,routes,rows,text,pair(2,addr,cap),out),status,value)
    heads++
  }
  "font sound routes type collection enum style api assert preview app data decoration atom keyframes timeline color-profile theme fn source test component members use".split(" ")
    .forEach((word,id)=>head(word+" X = Y\n",0,id))
  for(const word of ["always","after","never"]) head(word,0,24)
  for(const word of "size at epoch time-zone locale seed fresh before answer fail prefer".split(" ")) head(word,0,25)
  head(";",0,26)
  head("\n",0,27)
  const [newlineRows,newlineText]=lex("x\n")
  check(cap=>api.laser_cs_p_decl_head(1,0,newlineRows,newlineText,pair(2,addr,cap),out),0,26)
  heads++
  head("",0,27)
  head("/- timeline",0,28)
  head("unknown",18)
  head("shape",19)
  head("enum X\n",20)
  head("routes",22,"an app declares exactly one \x60routes\x60 table",1)
  for(const [sample,start,count,status,pos,id] of [
    ["timeline x\n",0,0,0,3,1],
    ["timeline x\ntimeline x\n",3,1,21,6,4],
    ["timeline x\ntimeline y\n",3,1,0,6,4],
    ["timeline\n",0,0,10,1,0xffffffff],
    ["timeline if\n",0,0,9,1,0xffffffff],
    ["timeline x y\n",0,0,11,2,1],
  ]) {
    const [rows,text]=lex(sample)
    mem.writeUInt32LE(0,stack)
    check(cap=>api.laser_cs_p_timeline_row(start,rows,text,pair(2,stack,count),
      pair(3,events,2),pair(4,addr,cap),out),status,
      status===21 ? "timeline \x60x\x60 is declared twice; first declared at 1:1" : start)
    assert.deepEqual([...state],[pos,id])
    lines++
  }
  console.log(heads,"Wasm declaration heads,",lines,"timelines,",short,"short loans matched")
}
let sigShort=0, sigParams=0, sigErrors=0
const signatureCases=repairCases("signatures",(u32,bytes,span)=>{
  const src=bytes(), action=u32(), end=u32(), error=bytes().toString()
  mem.set(src,source)
  assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,83,0,
    pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
    pair(4,order,65536),pair(5,stack,8192),out),0)
  assert.equal(words[24],0)
  const rows=pair(0,leaves,11*words[27]), text=pair(1,order,words[29])
  const tokens=new Uint32Array(mem.buffer,leaves,11*words[27])
  const state=new Uint32Array(mem.buffer,events,2)
  const params=new Uint32Array(mem.buffer,stack,8)
  let mode=action, pos=0, count=0
  function consume(kind) {
    assert.equal(tokens[11*pos],kind,src.toString())
    pos++
  }
  while(true) {
    const run=(n,m)=>api.laser_cs_p_signature_step(0,pos,mode,count,rows,text,
      pair(2,stack,n),pair(3,events,2),pair(4,addr,m),out)
    assert.equal(run(8,1024),0)
    const [status,value]=words.slice(24,26)
    const [next,name]=state
    assert.equal(name,next>1 ? 1 : 0xffffffff)
    const param=status===32 || status===33
    const failed=!param && ![34,35,46,47].includes(status)
    if(param || failed) {
      state.set([91,92])
      const capacity=param ? count*2+2 : 8
      assert.equal(run(param ? capacity-1 : capacity,failed ? value-1 : 0),0)
      assert.equal(words[24],0xffffffff)
      assert.deepEqual([...state],[91,92])
      sigShort++
      assert.equal(run(capacity,failed ? value : 0),0)
      assert.deepEqual([...words.slice(24,26)],[status,value])
      assert.deepEqual([...state],[next,name])
    }
    pos=next
    if(failed) {
      const id=({9:"expected-name",10:"expected-name",40:"duplicate-declaration",
        41:"legacy-fn-return",42:"writes-clause",43:"legacy-brace-block",
        44:"empty-block",48:"expected-expression"})[status] || "expected"
      assert.equal(error,"syntax-"+id)
      assert.equal(pos,end)
      const off=11*(status===40 ? pos-1 : pos)
      assert.deepEqual([...tokens.slice(off+1,off+5)],span())
      assert(mem.subarray(addr,addr+value).equals(bytes()))
      sigErrors++
      return
    }
    if(param) {
      assert.equal(params[2*count],value)
      assert.equal(params[2*count+1],status===32 ? count : 0xffffffff)
      if(status===32) consume(0)
      sigParams++
      count++
    } else if(status===34) {
      consume(0)
      mode=2
    } else {
      if(status!==35) consume(1)
      if(tokens[pos*11]!==9) consume(6)
      if(status===46) consume(8)
      break
    }
  }
  assert.equal(pos,end)
  assert.equal(error,"")
  assert.equal(count,u32())
  for(let i=0;i<count;i++) {
    assert.equal(params[2*i],u32())
    assert.equal(Number(params[2*i+1]!==0xffffffff),u32())
  }
})
console.log(signatureCases,"Wasm signatures,",sigParams,"parameters,",sigErrors,"errors,",sigShort,"short loans matched")
{
  let labels=0, indents=0, short=0
  function render(run,expected) {
    assert.equal(run(expected.length-1),0)
    assert.equal(words[24],0xffffffff)
    short++
    assert.equal(run(expected.length),0)
    assert.equal(words[24],expected.length)
    assert(mem.subarray(addr,addr+expected.length).equals(expected))
  }
  repairCases("expected",(u32,bytes)=>{
    const src=bytes(), mode=u32(), end=u32()
    bytes()
    const expected=bytes()
    if(mode!==0 && mode!==8) return
    mem.set(src,source)
    assert.equal(api.laser_cs_lex(pair(0,source,src.length),1,1,0,0,
      pair(1,raw,8192),pair(2,leaves,8192),pair(3,nodes,140),
      pair(4,order,65536),pair(5,stack,8192),out),0)
    assert.equal(words[24],0)
    const size=words[27], len=words[29]
    for(let i=0;i<size;i++) {
      const indent=Number(mem.readUInt32LE(leaves+44*i)===7)
      assert.equal(api.laser_cs_p_indent(i,pair(0,leaves,size*11),out),0)
      assert.deepEqual([...words.slice(24,26)],[indent,i+indent])
      indents++
    }
    const row=pair(0,leaves+44*end,11), text=pair(1,order,len)
    render(n=>api.laser_cs_p_spelling(row,text,pair(2,addr,n),out),expected)
    labels++
  })
  const duplicates=repairCases("dups",(u32,bytes)=>{
    const count=u32(), first=bytes()
    for(let i=1;i<count;i++) bytes()
    u32()
    bytes()
    const expected=bytes()
    mem.write("component",source)
    mem.set(first,events)
    render(n=>api.laser_cs_p_repeated(1,3,pair(0,source,9),pair(1,events,first.length),
      pair(2,addr,n),out),expected)
  })
  const constructs=["slot","if","each","A long name","π"]
  for(const name of constructs) {
    const size=mem.write(name,source)
    const run=(count,n)=>api.laser_cs_p_required(count,pair(0,source,size),pair(1,addr,n),out)
    render(n=>run(0,n),Buffer.from("\x60"+name+"\x60 needs a non-empty indented body"))
    assert.equal(run(2,0),0)
    assert.equal(words[24],0)
  }
  console.log(labels,"Wasm spellings,",duplicates,"duplicates,",indents,"indents,",
    constructs.length,"required blocks,",short,"short loans matched")
}
{
  const prior=new Uint32Array(mem.buffer,events,16)
  let conflicts=0, outcomes=0
  for(const kind of [14,19,21,22]) for(const names of [[],["x"],["xy","x","x","π"],["Two","two","Two","ɑ"]]) {
    const text=Buffer.from(names.join(""))
    mem.set(text,order)
    let offset=0
    for(const [i,name] of names.entries()) {
      prior[2*i]=offset
      offset+=Buffer.byteLength(name)
      prior[2*i+1]=offset
    }
    for(const name of ["x","xy","X","π","Two","two","ɑ","new"]) {
      const n=mem.write(name,source)
      assert.equal(api.laser_cs_p_decl_conflict(kind,pair(0,source,n),
        pair(1,order,text.length),pair(2,events,2*names.length),out),0)
      const first=kind===22 && names.length ? 0 : names.indexOf(name)
      assert.deepEqual([...words.slice(24,26)],first<0 ? [0,names.length] : [21,first])
      conflicts++
    }
  }
  for(const errors of [0,1,19,20,21,0xffffffff]) for(const normalize of [0,1]) for(const first of [0,1]) {
    assert.equal(api.laser_cs_p_file_outcome(errors,first,normalize,out),0)
    assert.equal(words[24],errors ? 2+first : normalize)
    outcomes++
  }
  console.log(conflicts,"Wasm declaration conflict probes,",outcomes,"file outcomes matched")
}
{
  const log=new Uint32Array(mem.buffer,raw,24)
  const state=new Uint32Array(mem.buffer,events,3)
  const projected=new Uint32Array(mem.buffer,stack,16)
  const calls=new Uint32Array(mem.buffer,leaves,10)
  const fixes=new Uint32Array(mem.buffer,nodes,3)
  log.set([0,1,7,11, 1,2,0,0, 2,3,0,0, 3,4,12,13, 4,5,14,20, 5,6,9,0])
  let probes=0, short=0
  for(const block of [0,1]) {
    const run=(a,b,c,n=24)=>api.laser_cs_p_expr_effects(block,pair(0,raw,n),
      pair(1,events,3),pair(2,stack,a),pair(3,leaves,b),pair(4,nodes,c),out)
    state.fill(0)
    for(const [a,b,c,at] of [[15,10,3,5],[16,9,3,4],[16,10,2,3]]) {
      assert.equal(run(a,b,c),0)
      assert.notEqual(words[24],0)
      assert.equal(words[25],at)
      assert.deepEqual([...state],[0,0,0])
      short++
    }
    assert.equal(run(16,10,3,23),0)
    assert.equal(words[24],0xffffffff)
    assert.deepEqual([...state],[0,0,0])
    assert.equal(run(16,10,3),0)
    assert.deepEqual([...words.slice(24,26)],[0,6])
    assert.deepEqual([...state],[4,2,1])
    assert.deepEqual([...projected],[0,1,7,11, 1,2,0,0, 3,4,0,0, 2,6,9,0])
    assert.deepEqual([...calls],[2,3,0,0,block, 4,5,14,20,block])
    assert.deepEqual([...fixes],[4,12,13])
    probes+=6
  }
  console.log(probes,"Wasm expression effects,",short,"short loans matched")
}
