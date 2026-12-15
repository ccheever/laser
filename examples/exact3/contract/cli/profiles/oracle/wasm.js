const fs = require('node:fs')
const assert = require('node:assert/strict')
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('profiles.wasm'))).exports
const base = w.memory.grow(8) * 65536
const data = new DataView(w.memory.buffer)
let pos
function slice(buf, width=1) {
  const header=pos
  data.setUint32(header,header+8,true)
  data.setUint32(header+4,buf.length/width,true)
  new Uint8Array(w.memory.buffer,header+8,buf.length).set(buf)
  pos=(header+buf.length+15)&~7
  return header
}
function invoke(name,...args) {
  assert.equal(w['laser_cli_'+name](...args,base),0,name)
  return Number(data.getBigInt64(base,true))
}
function scalar(name,...args) {
  invoke(name,...args)
  return data.getUint32(base,true)
}
const lines = path => fs.readFileSync(path,'utf8').trimEnd().split('\n')
const columns=lines(process.argv[2])
for (const row of columns) {
  const [kind,id,a,b] = row.split('\t')
  if(kind==='style') {
    assert.equal(scalar('admission',+id),+a)
    assert.equal(scalar('watch_admits',+id),+b)
  } else assert.equal(scalar('watch_admits_prop',+id),+a)
}
const rows=fs.readFileSync('harvest.log','utf8').split('\n').filter(Boolean)
for (const [i,row] of rows.entries()) {
  const [kind,s,m,e]=row.split('\t')
  const expected=Buffer.from(e,'hex')
  pos=base+8
  const a=slice(Buffer.from(s,'hex'))
  const arg=slice(Buffer.from(m,'hex'))
  const dst=slice(Buffer.alloc(32768,0xab))
  if(kind==='0') {
    assert.equal(scalar('watch_plain',a),expected.readUInt32LE())
    continue
  }
  let n
  if(kind==='1') n=invoke('check_manifest',a,arg,dst)
  if(kind==='6') n=invoke('compile_loaded_watch',a,arg,slice(Buffer.from('watch.contract')),dst)
  if(kind==='9') n=invoke('watch_paths',a,arg,dst)
  if(['2','7','8'].includes(kind)) {
    const list=slice(Buffer.alloc(2048))
    const count=invoke('handled',arg,list)
    assert(count>=0)
    data.setUint32(list+4,count,true)
    n=invoke('picker_check_manifest',a,arg,list,slice(Buffer.alloc(16384),4),dst)
  }
  if(kind==='3') n=invoke('terminal_check',a,dst)
  if(kind==='4') n=invoke('watch_check',a,dst)
  if(kind==='5') n=invoke('handled',arg,dst)
  assert.equal(n,expected.length,'length at '+i)
  assert.deepEqual(Buffer.from(w.memory.buffer,dst+8,n),expected,'bytes at '+i)
}
console.log('Wasm',columns.length,rows.length)
