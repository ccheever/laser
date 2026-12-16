// Feed the production wasm ABI directly. Parse integer tokens before JS can
// round a binary64 payload, a limit or a packed offset.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(mod).length, 0)
const port = new WebAssembly.Instance(mod).exports
const base = port.memory.grow(1) * 65536
let offset
let bytes = Buffer.from(port.memory.buffer)

function alloc(n) {
  const pos = offset
  offset += 8 * Math.ceil(n / 8)
  if (offset > bytes.length) {
    port.memory.grow(Math.ceil((offset - bytes.length) / 65536))
    bytes = Buffer.from(port.memory.buffer)
  }
  return pos
}

function slice(data, size) {
  const descriptor = alloc(8)
  const p = alloc(size * data.length)
  bytes.writeUInt32LE(p, descriptor)
  bytes.writeUInt32LE(data.length, descriptor + 4)
  for (let i = 0; i < data.length; i++) {
    if (size === 8) bytes.writeBigUInt64LE(BigInt(data[i]), p + i*8)
    else bytes.writeUIntLE(Number(data[i]), p + i*size, size)
  }
  return descriptor
}

const text = s => slice(Buffer.from(s), 1)
const word = (descriptor, i=0) => bytes.readBigUInt64LE(bytes.readUInt32LE(descriptor) + i*8)
function call(name, size, ...args) {
  const result = alloc(8)
  bytes.fill(255, result, result+8)
  const code = port['laser_lo_dispatch_' + name](...args, result)
  if (!bytes.length) bytes=Buffer.from(port.memory.buffer)
  assert.equal(code, 0, name)
  if (size === 8) return bytes.readBigUInt64LE(result)
  return BigInt(bytes.readUIntLE(result, size))
}
function data(view, n) {
  const start = bytes.readUInt32LE(view)
  return bytes.subarray(start, start+n)
}
const checkText = (view,n,want) => assert.deepEqual(data(view,Number(n)),Buffer.from(want))
function span(s,v) {
  const start = Number(v>>32n)
  return Buffer.from(s).subarray(start,start+Number(v&0xffffffffn)).toString()
}
const wordList = v => slice(v.map(BigInt),8)
const buffer = (n,width=1) => slice(Array(n).fill(0),width)
function replay([kind,...a]) {
  offset = base
  const dst = buffer(4096)
  if (kind === 'closure') {
    const [after,seeds,keep,visits] = a
    let edges=[]
    const rows=after.map(xs=>{
      const row=BigInt(edges.length)<<32n|BigInt(xs.length)
      edges.push(...xs)
      return row
    })
    assert.equal(call(kind,8,wordList(rows),slice(edges,4),slice(seeds,4),dst,buffer(rows.length,4)),BigInt(visits))
    assert.deepEqual(data(dst,keep.length),Buffer.from(keep))
  } else if (kind === 'text') {
    const [tier,subset,n,total,label,dir]=a
    for (const [i,want] of [label,dir].entries()) checkText(dst,call(kind,4,tier,i,subset,n,total,dst),want)
  } else if (kind === 'worker') {
    checkText(dst,call('worker_error',4,text(a[0]),dst),a[1])
    assert.equal(call('one_browser',4),BigInt(a[2]))
  } else if (kind === 'runs') {
    assert.equal(call(kind,1,a[0],a[1]),BigInt(a[2]))
  } else if (kind === 'error') {
    for (let i=0;i<2;i++) assert.equal(call(kind,4,text(a[0]),i),BigInt(a[1+i]))
  } else if (kind === 'limits') {
    const result=buffer(2,8)
    assert.equal(call(kind,1,...a.slice(0,6),result),1n)
    assert.deepEqual([word(result),word(result,1)],a.slice(6).map(BigInt))
  } else if (kind === 'commands') {
    const [w,s,names,host,tier,groups]=a
    const out=buffer(512,4)
    const n=Number(call(kind,4,wordList(w),text(s),wordList(names),host,tier,out))
    const read=i=>data(out,2048).readUInt32LE(i*4)
    const got=[]
    for(let i=0;i<n;) {
      const title=span(s,BigInt(names[read(i++)]))
      const size=read(i++), ids=[]
      for(let j=0;j<size;j++) ids.push(span(s,BigInt(w[5+read(i++)*28])))
      got.push([title,ids])
    }
    assert.deepEqual(got,groups)
  } else if (kind === 'select') {
    const [w,s,positions,shell,names,platform,tier,answer]=a
    const chosen=buffer(64,4)
    const result=call(kind,8,wordList(w),text(s),slice(positions,4),slice(shell,1),wordList(names),platform,tier,chosen,dst)
    if (typeof answer==='string') {
      const at=Number(result>>32n)
      assert.equal(data(dst,4096).subarray(at,at+Number(result&0xffffffffn)).toString(),answer)
      return
    }
    assert.equal(result,BigInt(answer[0].length))
    const spans=answer[0].map((_,i)=>BigInt(w[5+data(chosen,256).readUInt32LE(4*i)*28]))
    assert.deepEqual(spans.map(v=>span(s,v)),answer[0])
    const ends=buffer(128,4)
    const n=call('flags',4,text(s),wordList(names),tier,ends,dst)
    assert.equal(n,BigInt(answer[1].length))
    let start=0
    answer[1].forEach((flag,i)=>{
      const end=data(ends,512).readUInt32LE(4*i)
      assert.equal(data(dst,4096).subarray(start,end).toString(),flag)
      start=end
    })
    if(answer[2]) {
      const size=call('stem_input',4,text(s),wordList(spans),dst)
      const hash=require('node:crypto').createHash('sha256').update(data(dst,Number(size))).digest()
      checkText(dst,call('stem',4,text('HEAD'),slice(hash,1),dst),answer[2])
    }
  } else {
    const width={setting:8,parse:4,wrapper:1,processor:4}[kind]
    assert.equal(call(kind,width,text(a[0])),BigInt(a[1]))
  }
}
const lines=fs.readFileSync(process.argv[3],'utf8').trim().split('\n')
for (const row of lines) {
  const value=JSON.parse(row,(_,v,ctx)=>typeof v==='number' && !Number.isSafeInteger(v) && Number.isInteger(v) ? BigInt(ctx.source) : v)
  replay(value)
}
console.log(lines.length)
