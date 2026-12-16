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
  return ['option','count','steps','plan'].includes(op) ? bytes().readBigUInt64LE(ret) : bytes().readUIntLE(ret,op==='counts'?1:4)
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

const framed=words=>slice(Buffer.concat(words.flatMap(w=>{
  const n=Buffer.alloc(4)
  n.writeUInt32LE(Buffer.byteLength(w))
  return [n,Buffer.from(w)]
})))
for(const [name,named,excluded,member,result] of [
  ['leaf',['le?*@1'],[],0,1],['leaf',[],[],1,1],['leaf',[],[],0,0],
  ['leaf',['*'],['leaf'],1,0],['leaf',['#id'],[],0,1],['x🦀ab',['?*a?'],[],0,1],
  ['x🦀ab',['x?ab'],[],0,1],['xaaab',['*ab'],[],0,1],['abc',['*bb'],[],1,0],
  ['a\nb',['a?b','a*b'],[],1,0],['ab',['ab*'],[],0,1],['ab',['a??'],[],0,0]
]) {
  at=base
  assert.equal(call('package',text(name),text('#id'),framed(named),framed(excluded),member),result)
}
for(const [line,ws,target,doc,flags,argv] of [
  ['cargo test filter',0,0,0,8,['test','--no-run','--message-format=json']],
  ['cargo test --workspace filter',0,0,1,24,['test','--workspace','--doc','--','filter']],
  ['cargo test --manifest-path=a',1,0,0,2,[]],
  ['cargo test --manifest-path=a',1,1,0,8,['test','--manifest-path=a','--no-run','--message-format=json']],
  ['cargo test --manifest-path=a',0,0,0,2,[]],
  ['cargo test --doc -- x',0,0,0,4,['test','--doc','--message-format=json','--','x']],
  ['cargo clippy -- -Dwarnings',0,0,0,0,['clippy','--message-format=json-render-diagnostics','--','-Dwarnings']],
  ['cargo build --all',0,1,0,48,['build','--all','--message-format=json']],
  ['cargo run --bin hé -- arg',0,1,0,0,['build','--bin','hé','--message-format=json']],
  ['cargo foo',0,0,0,1,[]]
]){
  at=base
  const dst=slice(Buffer.alloc(500)), expected=framed(argv)
  const result=call('plan',text(line),ws,target,doc,slice(Buffer.alloc(500)),slice({length:100},8),dst)
  assert.equal(Number(result>>32n),flags,line)
  const n=bytes().readUInt32LE(expected+4)
  assert.equal(Number(result&0xffffffffn),n,line)
  assert.equal(read(dst,n),read(expected,n),line)
}
at=base
let names=''
function token(s) {
  const t=(BigInt(names.length)<<32n)+BigInt(s.length)
  names+=s
  return t
}
const jobs=slice([token('z'),1,2,3,token('early-target'),token('b'),token('a'),token('2'),token('1'),token('2'),
  none,1,1,1,token('early-target'),token('b'),token('0'),token('x'),0,1,0,token('q')],8)
const pairs=slice({length:24},8), table=text(names)
assert.equal(call('private_targets',table,jobs,slice({length:2},8)),0xffffffff)
assert.equal(call('private_targets',table,jobs,pairs),22)
assert.deepEqual(Array.from({length:22},(_,i)=>span(table,word(pairs,i))),['a',null,'a','1','a','2','b',null,'b','0','b','1','b','2','x',null,'z',null,'z','1','z','2'])
assert.equal(call('private_targets',table,slice([none],8),pairs),0xfffffffe)

function scenario(operation,input,cap=256) {
  at=base
  const state=slice(Array(20).fill(0),8), buf=slice(Buffer.alloc(cap)), arg=slice(input)
  const get=i=>Number(word(state,i))
  const send=(action,seq=get(1),value=1,err=0,body='',gen=0)=>{
    Buffer.from(body).copy(bytes(),ptr(buf)+get(9))
    return call('step',action,operation,arg,state,buf,slice([seq,value,err,0,gen,Buffer.byteLength(body)],8))
  }
  return {get,send,buf}
}
const initial=Buffer.alloc(16)
initial.writeBigUInt64LE(2n)
initial.writeBigUInt64LE(12n,8)
const input=Buffer.concat([initial,Buffer.from('/ra/Cargo.tomlunused\0a/Cargo.toml\0')])
for(const [first,doc,status,code] of [
  [0,'{"root":null}',1,4],[0,'bad',1,5],[0,'{"root":"/rubbish"}',0,1],
  [0,'{"root":"/r/other/Cargo.toml"}',0,1],[1,'{}',1,3],
  [0,'{"root":null,"extra":[],"r\\u006fot":"/r/a/Cargo.toml"}',0,0]
]){
  const {get,send,buf}=scenario(3,input)
  assert.equal(send(0),6)
  assert.equal(send(1,0),0)
  assert.equal(send(1,1,1,0,'',1),0)
  assert.equal(get(11),4)
  assert.equal(send(1,1,1,first,'/r/a/Cargo.toml'),12)
  assert.equal(read(buf,get(8)),'cargo\0locate-project\0--workspace\0--manifest-path\0a/Cargo.toml')
  const next=send(1,2,1,0,doc)
  if(code===0){
    assert.equal(next,6)
    assert.equal(send(1,3,1,0,'/r/a/Cargo.toml'),0)
    assert.equal(read(buf,get(12)),'a')
  } else assert.equal(next,0)
  assert.deepEqual([get(11),get(15)],[status,code])
}
for(const op of [3,4,6]){
  const {get,send}=scenario(op,op===3?input:Buffer.from('true'))
  assert.equal(send(0),op===3?6:op===4?20:12)
  assert.equal(send(2),0)
  if(op===6) assert.equal(send(1,1,1,77),20)
  if(op!==3) assert.equal(send(1,get(1),1,88),0)
  assert.equal(get(11),2)
  assert.equal(send(0),0)
  if(op===6) assert.equal(get(15),77)
}
assert.equal(call('identify',text('a'),text('b'),1,1,1,1,1,1),1)
assert.equal(call('identify',text('a'),text('a'),1,1,1,1,1,1),14)
assert.equal(call('identify',text(''),text('b'),1,1,1,1,1,1),1)
assert.equal(call('script',3,text(''),text(''),text(''),0,0,slice(Buffer.alloc(8))),0)
assert.equal(call('script',1,text(''),text(''),text(''),0,0,slice(Buffer.alloc(8))),0xffffffff)
