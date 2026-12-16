// Production ABI. Allocate outside the initial Wasm image and reacquire
// the buffer after any K call that might grow the memory.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const instance = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])))
const api = instance.exports
const base = api.memory.grow(16) * 65536
const bytes = () => Buffer.from(api.memory.buffer)
let at
function alloc(n) {
  const start = at
  at += Math.ceil(n / 8) * 8
  assert(at < base + 1048576)
  return start
}
function slice(data, width = 1) {
  const desc = alloc(8)
  const buf = alloc(data.length * width)
  bytes().writeUInt32LE(buf,desc)
  bytes().writeUInt32LE(data.length,desc+4)
  if (width === 1) data.copy(bytes(),buf)
  else if (Array.isArray(data)) data.forEach((v,i) => bytes().writeBigUInt64LE(BigInt(v),buf+i*width))
  return desc
}
const text = s => slice(Buffer.from(s))
const ptr = d => bytes().readUInt32LE(d)
const word = (d,i) => bytes().readBigUInt64LE(ptr(d)+i*8)
const none = (1n<<64n)-1n
const read = (d,n,off=0) => bytes().toString('utf8',ptr(d)+off,ptr(d)+off+n)
const span = (d,t) => t===none ? null : read(d,Number(t&0xffffffffn),Number(t>>32n))
function call(op,...args) {
  const ret = alloc(8)
  assert.equal(api['laser_lo_artifacts_'+op](...args,ret),0,op)
  return ['option','count','steps'].includes(op) ? bytes().readBigUInt64LE(ret) : bytes().readUInt32LE(ret)
}
function compare([op,s,n]) {
  at=base
  const data=slice(Buffer.alloc(2048)), dst=slice(Buffer.alloc(2048)), rows=slice({length:512},8)
  const arg=typeof s==='string' ? text(s) : 0
  const token = i => span(data,word(rows,i))
  switch (op) {
    case 'count':
      return assert.equal(call(op,arg,1),BigInt(n))
    case 'relative':
    case 'directory': {
      const len=call(op,arg,dst)
      return assert.equal(len===0xffffffff?null:read(dst,len),n)
    }
    case 'policy':
      return assert.equal(call(op,...s.map(Number)),n)
    case 'key': {
      const len=call(op,arg,text(n[0]??''),Number(n[0]!=null),data,rows,dst)
      return assert.equal(len===0?null:read(dst,len),n[1])
    }
    case 'option': {
      const t=call(op,arg,text(n[0]),text(n[1]))
      return assert.equal(t===none-1n?'NEXT':span(arg,t),n[2])
    }
    case 'parse': {
      const ok=call(op,arg,data,rows)
      assert.equal(ok,Number(n!=null))
      if (!ok) return
      const [words,args,env,manifest,...flags]=n
      assert.deepEqual([0,1,2].map(i=>Number(word(rows,i))),[words.length,args.length,Object.keys(env).length])
      assert.equal(token(3),manifest)
      flags.forEach((v,i)=>assert.equal(word(rows,i+4),BigInt(v)))
      const items=[...Object.keys(env).sort().flatMap(k=>[k,env[k]]),...words,...args]
      return items.forEach((w,i)=>assert.equal(token(i+9),w))
    }
    case 'steps': {
      const size=call(op,arg,data,rows)
      if (!n) return assert.equal(size,none)
      let i=0
      for (const [join,assign,words] of n) {
        assert.equal(token(i++),join)
        assert.equal(word(rows,i++),BigInt(assign.length))
        assert.equal(word(rows,i++),BigInt(words.length))
        for (const w of [...assign,...words]) assert.equal(token(i++),w)
      }
      return assert.equal(size>>32n,BigInt(i))
    }
    case 'chain': {
      const ends=slice({length:256},4)
      const count=call(op,arg,data,rows,dst,ends)
      assert.equal(count,n?.length??0)
      let start=0
      for (let i=0;i<count;i++) {
        const end=bytes().readUInt32LE(ptr(ends)+4*i)
        assert.equal(read(dst,end-start,start),n[i])
        start=end
      }
      return
    }
    case 'evidence': {
      const [log,blocking,,known,passed,,after]=n
      const spans=[]
      let meta=''
      for (const [manifest,path,name,kind] of known) {
        for (const v of [manifest,'',path,name,['','lib','bin','example','test','bench'][kind??0]]) {
          spans.push(BigInt(Buffer.byteLength(meta))<<32n|BigInt(Buffer.byteLength(v)))
          meta+=v
        }
      }
      const verdict=call(op,arg,text(log),Number(blocking),text(meta),slice(spans,8),data,rows)
      assert(verdict<4)
      assert.equal(Boolean(verdict&2),passed)
      return assert.equal(passed ? log : log+read(dst,call('refusal',dst)),after)
    }
    default: throw Error(op)
  }
}
const cases=fs.readFileSync('oracle/vectors.jsonl','utf8').trim().split('\n')
for (const [i,row] of cases.entries()) {
  try { compare(JSON.parse(row.replace(/,18446744073709551615\]$/,',"18446744073709551615"]'))) }
  catch(e) { console.error(i,row); throw e }
}
console.log('Wasm vectors',cases.length)
