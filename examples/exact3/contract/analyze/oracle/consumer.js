// Import the provider from a separate K root. Only the reference side
// derives the CLI's message join from the committed Rust error records.
const assert = require('node:assert/strict'), fs = require('node:fs')
const m = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('wrapper.wasm'))).exports
const a = m.memory.grow(16)*65536, b = Buffer.from(m.memory.buffer)
const full = 0xffffffff
function slice(at, offset, length) {
  b.writeUInt32LE(a+offset, a+at)
  b.writeUInt32LE(length, a+at+4)
  return a+at
}
function run(x, compact, work=65536, out=65536) {
  assert(x.length < 65472)
  x.copy(b,a+64)
  b.fill(0,a+65536,a+327680)
  b.fill(0xa5,a+327680,a+393216)
  const trap=m.laser_consume(slice(0,64,x.length),slice(8,65536,work),
    slice(16,327680,out),slice(24,40,2),+compact,a+32)
  assert.equal(trap,0)
  const size=b.readUInt32LE(a+40)
  assert(size<=65536)
  return [b.readUInt32LE(a+32),size,b.readUInt32LE(a+44),b.subarray(a+327680,a+327680+size)]
}
function joined(y) {
  const messages=[]
  for(let i=0;i<y.length;){
    const idEnd=y.indexOf(0,i), start=idEnd+5, end=y.indexOf(0,start)
    assert(idEnd>=i && end>=start)
    if(idEnd>i)messages.push(Buffer.from(y.subarray(start,end).map(c=>c===254?0:c)).toString())
    i=end+1
  }
  return Buffer.from(messages.join('; '))
}
const data={success:0,errors:0,panic:0,wrappers:0}
let ok=false,refused=false,multiple=false
for(const line of fs.readFileSync(process.argv[2],'utf8').trim().split('\n')){
  const [op,xx,yy]=line.split(':')
  if(op!=='7')continue
  const x=Buffer.from(xx,'hex'), y=Buffer.from(yy,'hex')
  const expected=!y.length?0:y[0]===255?2:1
  const [status,size,,raw]=run(x,false)
  assert.equal(status,expected)
  assert.equal(size,y.length)
  assert.deepEqual(raw,y)
  data[['success','errors','panic'][expected]]++
  const [again,bytes,n,buf]=run(x,true)
  assert.equal(again,status)
  assert.equal(bytes,size)
  if(expected===1){
    const want=joined(y)
    assert.equal(n,want.length)
    assert.deepEqual(buf.subarray(0,n),want)
    assert.deepEqual(run(x,false,65536,y.length-1).slice(0,2),[full,0])
  }else assert.equal(n,full)
  if(x.includes('__AssertHost_Counter')){
    data.wrappers++
    ok ||= status===0
    refused ||= status===1
    multiple ||= status===1 && joined(y).includes('; ')
  }
}
assert(ok && refused && multiple && data.panic)
const empty=Buffer.alloc(26)
empty[1]=255
empty[6]=26
assert.deepEqual(run(empty,false,25).slice(0,2),[full,0])
assert.deepEqual(run(Buffer.alloc(0),false).slice(0,2),[full-1,0])
assert.deepEqual(run(empty,false,26,full-2).slice(0,2),[full-2,0])
for(const [s,n,body,want] of [[1,7,[97,0,0,0,0,0,0],0],[1,8,[97,0,0,0,0,0,0],full],
    [1,6,[97,0,0,0,0,0],full],[1,7,[97,0,0,0,0,0,98],full],[1,1,[97],full]]){
  Buffer.from(body).copy(b,a+64)
  assert.equal(m.laser_compact_fixture(s,n,slice(0,64,body.length),a+32),0)
  assert.equal(b.readUInt32LE(a+32),want)
}
console.log(JSON.stringify(data))
