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
  return ['option','count','steps'].includes(op) ? bytes().readBigUInt64LE(ret) : bytes().readUIntLE(ret,op==='counts'?1:4)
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
// A log can overflow even when both individual counts fit.
at=base
const overflowing=text('running 18446744073709551615 tests\nrunning 2 tests')
assert.equal(call('count',overflowing,0),1n)
assert.equal(api.laser_lo_artifacts_count(overflowing,1,alloc(8)),2)
assert.equal(call('directory',text('a'),slice(Buffer.alloc(63))),0)
assert.equal(call('directory',text('a'),slice(Buffer.alloc(64))),64)
assert.equal(call('relative',text('Cargo.toml'),slice(Buffer.alloc(9))),0xffffffff)
assert.equal(call('count',slice(Buffer.from([0xff])),0),0n)
assert.equal(call('cache',text('cache:apple-auth'),1),1)
assert.equal(call('cache',text('cache:carrier'),1),1)
assert.equal(call('cache',text('cache:carrier'),0),4)
assert.equal(call('cache',text('build:android-tool-apk'),1),2)
assert.equal(call('cache',text('build:android-tool-apk'),0),0)
assert.equal(call('cache',text('cache:apple'),1),0)
for (const [file,mode,debug] of [['private',0,0],['wrapper',1,0],['wrapper-debug',1,1],['simulator',2,0]]) {
  at=base
  const expected=fs.readFileSync('oracle/'+file+'.txt','utf8')
  const dest=slice(Buffer.alloc(expected.length))
  const n=call('script',mode,text("/root's checkout"),text("/cache/child's guard"),
    text(mode===2?"/a path:/other's bin":"/actual/cargo"),debug,debug,dest)
  assert.equal(n,expected.length)
  assert.equal(read(dest,n),expected)
}
at=base
const totals = slice([1,0,0,1,2],8)
assert.equal(call('accumulate',totals,slice([0,0,11,3,4],8),0,1),0)
assert.deepEqual([0,1,2,3,4].map(i=>word(totals,i)),[0n,0n,11n,4n,6n])
assert.equal(call('accumulate',totals,slice([0,1,7,1,1],8),1,1),0)
assert.deepEqual([0,1,2,3,4].map(i=>word(totals,i)),[0n,0n,7n,4n,6n])
assert.equal(call('accumulate',totals,slice([0,1,9,3,2],8),0,1),1)
assert.equal(call('accumulate',totals,slice([1,0,0,1,1],8),0,1),1)
assert.deepEqual([0,1,2,3,4].map(i=>word(totals,i)),[0n,1n,9n,7n,8n])
const counts=slice([9,9],8)
assert.equal(call('counts',text('build\r\nbuild\nxbuild\ndenied'),counts),1)
assert.equal(word(counts,0),2n)
assert.equal(word(counts,1),1n)
const docs=text('{"json":1}\r\n\r\nlog')
const output=slice(Buffer.alloc(64))
assert.equal(read(output,call('documentation',docs,1,output)),'\nlog\n')
assert.equal(read(output,call('documentation',docs,0,output)),'{"json":1}\r\n\r\nlog')
function evidence(command,log,expected) {
  at=base
  const verdict=call('evidence',text(command),text(log),1,text(''),slice([],8),slice(Buffer.alloc(512)),slice({length:256},8))
  assert.equal(verdict,expected)
}
const passed='test result: ok. 1 passed; 0 failed;\n'
evidence('cargo test --bin tool_two','Running unittests src/main.rs (tool-two-abcd)\n'+passed,3)
evidence('cargo test --bin tool-two','Running unittests src/main.rs (toolXtwo-abcd)\n'+passed,1)
evidence('cargo test --bin tool_two','Running unittests src/main.rs (toolXtwo-abcd)\n'+passed,1)
evidence('cargo test -- --skip abc',passed+'\nrunning 2 tests\ntest result: ok. 0 passed; 0 failed;\n',3)
evidence('cargo test --lib','Running unittests src/lib.rs (leaf-xyz)\n'+passed,3)
evidence('cargo test','',2)
evidence('cargo test tiny','test tiny ... ignored\ntest result: ok. 0 passed; 0 failed; 1 ignored;\nrunning 1 test\ntest tiny ... ok\n'+passed,1)
evidence('cargo test tiny','test tiny ... ignored\ntest result: ok. 0 passed; 0 failed;X1 ignored;\nrunning 1 test\ntest tiny ... ok\n'+passed,3)
