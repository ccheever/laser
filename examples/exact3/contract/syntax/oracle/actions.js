// Rust regenerates this capture during cursor/check.sh. Its byte-for-byte
// comparison against the same archive is required before publishing.
const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
const zlib = require("node:zlib")
const archive = zlib.gunzipSync(fs.readFileSync(path.join(__dirname, "vectors/repairs.lsrk.gz"))).toString()
function captureSet(name) {
  const line=archive.split("\n").find(x=>x.startsWith("const CS_CURSOR_"+name+": "))
  assert(line)
  return Buffer.from(line.split('"')[1].replaceAll("\\x",""), "hex")
}
let vectors=captureSet("STATEMENTS")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("graph.wasm"))).exports
const heap = api.memory.grow(3) * 65536
let data = Buffer.from(api.memory.buffer)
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
const view=loan(8192), leased=[]
let statements=0,expressions=0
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
function run(src,depth,origin,expected) {
  const parse=origin===87 ? api.laser_cs_p_action_line : api.laser_cs_p_action
  const label=src.toString()+" at depth "+depth
  assert(src.length<=1024)
  data.set(src,source.start)
  data.writeUInt32LE(src.length,source.descriptor+4)
  assert.equal(api.laser_cs_lex(source.descriptor,1,1,origin,0,raw.descriptor,tokens.descriptor,
    errors.descriptor,text.descriptor,stack.descriptor,result),0)
  assert.equal(data.readUInt32LE(result),0)
  assert.equal(data.readUInt32LE(result+16),0)
  const count=data.readUInt32LE(result+12)
  data.fill(0,state.start,state.start+96)
  data.writeUInt32LE(count,state.start+4)
  data.writeUInt32LE(1,state.start+28)
  data.writeUInt32LE(depth,state.start+32)
  if (expected.length>0) {
    // Refuse the short message before publishing the cursor or lengths.
    const before=Buffer.from(data.subarray(state.start,state.start+96))
    data.writeUInt32LE(expected.length-1,msg.descriptor+4)
    assert.equal(parse(...args,result),0)
    assert.equal(data.readUInt32LE(result),100,label)
    assert(data.subarray(state.start,state.start+96).equals(before),label)
    data.writeUInt32LE(2048,msg.descriptor+4)
  }
  assert.equal(parse(...args,result),0)
  const code=data.readUInt32LE(result), id=data.readUInt32LE(result+4)
  // Preserve the actual initialized prefixes for a second run through
  // the generated native bindings. Exclude all uncommitted scratch.
  const header=Buffer.alloc(12)
  header.writeUInt32LE(src.length)
  header.writeUInt32LE(depth,4)
  header.writeUInt32LE(origin,8)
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
  if(code===0) checkLease(id,label)
  return {code,id,label}
}
while(offset<vectors.length) {
  const src=bytes(), depth=word(), end=word(), failure=bytes().toString()
  const tag=failure ? null : word(), expected=bytes(), span=[word(),word(),word(),word()]
  const {code,id,label}=run(src,depth,87,failure?expected:Buffer.alloc(0))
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

Object.assign(failures,{
  35:"syntax-legacy-else-if",36:"syntax-else-keyword",37:"syntax-legacy-brace-block",
  38:"syntax-empty-block",39:"syntax-empty-block",40:"syntax-empty-block",41:"syntax-empty-block",
  42:"syntax-legacy-brace-block",46:"syntax-duplicate-declaration",47:"syntax-duplicate-declaration",
  48:"contract-match-arms",49:"contract-match-arms",50:"syntax-enum-match",
  51:"syntax-expected",52:"syntax-expected",53:"syntax-legacy-brace-block",
  54:"syntax-legacy-brace-block",55:"syntax-legacy-brace-block",403:"syntax-expected-newline"
})
function fields(id,kind,tag) {
  assert(id<state.word(16))
  const at=4*id
  assert.equal(rows.word(at),kind)
  if (tag!==undefined) assert.equal(rows.word(at+1),tag)
  const lo=rows.word(at+2),hi=rows.word(at+3)
  assert(lo<=hi && hi<=state.word(17))
  return Array.from({length:hi-lo},(_,i)=>Number(data.readBigUInt64LE(cells.start+8*(lo+i))))
}
function checkSpan(id,token,label) {
  assert(token<state.word(1))
  assert.deepEqual(fields(id,2,0),[1,2,3,4].map(i=>tokens.word(11*token+i)).concat(0),label)
}
function list(id) {
  assert(id<state.word(18))
  assert.equal(data[kinds.start+id],1)
  const lo=ranges.word(2*id),hi=ranges.word(2*id+1)
  assert(lo<=hi && hi<=state.word(19))
  return Array.from({length:hi-lo},(_,i)=>edges.word(lo+i))
}
// Compute the expected preorder independently from the raw grammar
// fields used in the Rust differential checks. Keep ABI scratch and
// the original capture separate so the existing trace is unchanged.
function checkLease(root,label) {
  const wanted=[]
  function gate(subject) {
    if(subject===0xffffffff) return []
    const id=fields(subject,79)[2]
    return id===0xffffffff ? [] : [id]
  }
  function walk(id,kind) {
    const tag=rows.word(4*id+1),f=fields(id,kind),[a,b,c,d]=f
    const site=fields(f.at(-1),2,0)
    let children=[],values=[]
    if(kind===51) {
      statements++
      switch(tag) {
        case 0: case 1: values=[b]; break
        case 2: values=list(b); break
        case 3: values=list(c); break
        case 4: case 5: case 6: break
        case 7: values=[a];children=list(b).concat(list(c)); break
        case 8: values=[a];children=list(fields(b,182)[1]).concat(list(c)); break
        case 9: values=[a,...gate(b)];children=list(c).flatMap(x=>list(fields(x,83)[1])); break
        case 10: values=list(b);children=list(c); break
        default: assert.fail(label)
      }
    } else {
      expressions++
      switch(tag) {
        case 0: case 1: case 3: case 4: case 7: case 19: break
        case 2: children=list(a).filter(x=>rows.word(4*x+1)===1).map(x=>fields(x,59)[0]); break
        case 5: children=list(a); break
        case 6: case 8: case 20: case 23: children=[a]; break
        case 9: children=[a,...list(b)]; break
        case 10: children=list(b); break
        case 11: case 12: case 21: children=[b]; break
        case 13: case 22: children=[b,c]; break
        case 14: children=[a,b,c]; break
        case 15: children=[a,c,d]; break
        case 16: children=[c]; break
        case 17: children=list(c); break
        case 18: children=[a,...gate(b),...list(c).map(x=>fields(x,81)[1])]; break
        default: assert.fail(label)
      }
    }
    wanted.push(id,kind,tag,site[3],site[4],children.length,...children)
    for(const expr of values) walk(expr,58)
    for(const child of children) walk(child,kind)
  }
  walk(root,51)
  const pools=[rows,cells,ranges,kinds,edges,buf]
  const capacities=pools.map(x=>data.readUInt32LE(x.descriptor+4))
  const sizes=[4*state.word(16),state.word(17),2*state.word(18),state.word(18),state.word(19),state.word(20)]
  for(const [i,x] of pools.entries()) data.writeUInt32LE(sizes[i],x.descriptor+4)
  const inspect=api.laser_cs_p_tree_view
  assert(wanted.length<=8192)
  for(const size of [wanted.length-1,wanted.length]) {
    data.writeUInt32LE(size,view.descriptor+4)
    assert.equal(inspect(root,...pools.map(x=>x.descriptor),view.descriptor,result),0,label)
    data=Buffer.from(api.memory.buffer)
    assert.equal(data.readUInt32LE(result),size===wanted.length?size:0xffffffff,label)
  }
  assert.deepEqual(Array.from({length:wanted.length},(_,i)=>view.word(i)),wanted,label)
  for(const [i,x] of pools.entries()) data.writeUInt32LE(capacities[i],x.descriptor+4)
  leased.push(Buffer.from(data.subarray(result,result+4)),Buffer.from(data.subarray(view.start,view.start+wanted.length*4)))
}
function control(name,origin) {
  vectors=captureSet(name)
  offset=0
  let ok=0,bad=0
  while(offset<vectors.length) {
    const src=bytes(),depth=word(),multi=origin===97 && word(),end=word(),disabled=word()
    const binder=origin===97 && word(),failure=bytes().toString()
    const message=failure ? bytes() : Buffer.alloc(0)
    const {code,id,label}=run(src,depth,origin,message)
    assert.deepEqual([state.word(0),state.word(8)],[end,depth],label)
    let skipped=0,actualBinder=0xffffffff
    for(let i=0;i<state.word(7);i++) if(events.word(i*4+2)===8) skipped++
    assert.equal(skipped,disabled,label)
    for(let i=0;i<state.word(21);i++) {
      if(maps.word(i*4)===2 && maps.word(i*4+1)===0) actualBinder=maps.word(i*4+2)
    }
    if(origin===97) assert.equal(actualBinder,binder,label)
    if(failure) {
      const diagnostic=code===202 ? ({8:"syntax-expected",10:"syntax-expected-name"})[id] : failures[code]
      assert.equal(diagnostic,failure,label+" status "+code+"/"+id)
      assert.deepEqual(data.subarray(msg.start,msg.start+state.word(14)),message,label)
      assert.deepEqual([10,11,12,13].map(state.word),[word(),word(),word(),word()],label)
      bad++
      continue
    }
    assert.equal(code,0,label)
    ok++
    if(origin===93) {
      let branch=id
      for(let n=word();n>0;n--) {
        const [cond,yes,no,span]=fields(branch,51,7)
        checkSpan(span,word(),label)
        fields(cond,58)
        assert.equal(list(yes).length,word(),label)
        const tail=list(no),size=word()
        assert.equal(tail.length,n===1?size:1,label)
        branch=tail[0]
      }
    } else {
      const key=bytes(),tag=word()
      assert.equal(tag,multi?9:8,label)
      const [subject,a,b,span]=fields(id,51,tag)
      fields(subject,58)
      checkSpan(span,0,label)
      if(multi) {
        assert.equal(a,0xffffffff)
        const arms=list(b)
        assert.equal(arms.length,word(),label)
        for(const row of arms) {
          const [pattern,body,at]=fields(row,83,0)
          fields(pattern,80)
          checkSpan(at,word(),label)
          assert.equal(list(body).length,word(),label)
        }
      } else {
        const [text,body]=fields(a,182,0)
        assert.deepEqual(data.subarray(buf.start+ranges.word(2*text),buf.start+ranges.word(2*text+1)),key,label)
        assert.deepEqual([list(body).length,list(b).length],[word(),word()],label)
      }
    }
  }
  assert.equal(offset,vectors.length)
  assert.deepEqual([ok,bad],origin===93?[40,47]:[36,55])
  console.log(name,ok,"Wasm control rows,",bad,"refusals")
}
control("BRANCHES",93)
control("MATCHES",97)
assert.equal(leased.length,240)
console.log(leased.length/2,"Wasm syntax leases,",statements,"statements,",expressions,"expressions")
if (process.argv[2]) {
  fs.writeFileSync(process.argv[2],Buffer.concat(trace))
  fs.writeFileSync("leased.bin",Buffer.concat(leased))
}
