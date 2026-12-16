// Staged after wasm.js, using its wire helpers and the same instance.
const zero = (n,width=8) => slice(Array(n).fill(0n),width)
const ptr = p => bytes.readUInt32LE(p)
const small = (p,i=0) => bytes.readUInt32LE(ptr(p)+4*i)
const unpack = (p,w) => bytes.toString('utf8',ptr(p)+Number(w>>32n),ptr(p)+Number((w>>32n)+(w&0xffffffffn)))
const nil = 0xffffffffffffffffn
const f64 = x => {const b=Buffer.alloc(8); b.writeDoubleLE(x);return b.readBigUInt64LE()}
const rows = fs.readFileSync(process.argv[4],'utf8').trim().split('\n').map(s=>JSON.parse(s))
for(const [tag,s,x,y] of rows) {
  offset=base
  if(tag==='paths') assert.equal(call(tag,4,text(s)),BigInt(x),s)
  else if(tag==='early_target') {
    const dst=zero(64,1)
    assert.equal(call(tag,1,BigInt(s),dst),1n)
    assert.equal(unpack(dst,64n),x)
  } else {
    assert.equal(tag,'parse')
    const dst=zero(Buffer.byteLength(s),1), lines=zero(40), slots=zero(24), progress=zero(4,4)
    const status=call(tag,4,text(s),false,dst,lines,slots,progress)
    assert.equal(small(progress),x,s)
    if(y.Err) {assert(status>=16n,s);continue}
    assert.equal(status,0n,s)
    assert.equal(small(progress,1),y.Ok.length)
    bytes.writeUInt32LE(y.Ok.length*3,slots+4)
    y.Ok.forEach(([name,prep,a,b,kind],i)=>{
      const row=word(slots,3*i), j=5*Number(row)
      assert.equal(unpack(dst,word(lines,j)),name)
      assert.equal(word(lines,j+1)===nil?null:unpack(dst,word(lines,j+1)),prep)
      assert.equal(word(lines,j+2),BigInt(a))
      assert.equal(word(lines,j+3),BigInt(b))
      assert.equal(word(lines,j+4),BigInt(kind))
      assert.equal(call('lookup',4,dst,lines,slots,text(name),text(prep||''),prep!==null),row)
    })
    for (const miss of ['~','aa','aaa','a\0','🧡']) {
      assert.equal(call('lookup',4,dst,lines,slots,text(miss),text(''),false),0xffffffffn)
    }
  }
}
console.log(rows.length)
offset=base
for(const [i,expected] of [1n,0n,0xffffffffn].entries())assert.equal(call('host',4,i),expected)
for(let m=0;m<256;m++){
  const flags=Array.from({length:8},(_,i)=>(m>>i)&1), out=zero(4,4)
  assert.equal(call('audit',1,slice(flags,1),out),1n)
  const record=call('resolve',4,flags[1],flags[2],!!(m&57))
  const bounds=call('resolve',4,flags[3],flags[4],!!(m&65))
  const have=r=>r===1n||r===2n
  const run=flags[7]&&(have(record)||have(bounds))
  assert.deepEqual([0,1,2,3].map(i=>small(out,i)),[Number(record),Number(bounds),+run,+(run&&have(record)&&flags[5])])
}
assert.equal(call('audit',1,zero(7,1),zero(4,4)),0n)
assert.equal(call('audit',1,zero(8,1),zero(3,4)),0n)
assert.equal(call('audit',1,slice([0,1,0,1,0,0,1,2],1),zero(4,4)),0n)
const fmt=zero(400,1)
for(const x of [0,0.00048828125,0.0009765625,0.0625,0.1875,0.5,2.3125,2**49,2**50,2**52]) {
  const n=call('report',4,text('x'),true,3,f64(x),1n,2n,fmt)
  const want=x===0.0625?'0.062':x===2.3125?'2.312':x.toFixed(3)
  assert(unpack(fmt,n).startsWith('[x] cold replay reads '+want+' s above'),String(x))
}
const one=f64(1),two=f64(2),three=f64(3)
for(const [bits,want] of [[0,0],[1024,50],[1+16,4],[1+16+1024,12],[1+8+1024,0],[1+2+1024,35],[1+128+1024,82],[1+512+1024,0],[1+1024,14],[32768,0xffffffff]]) {
  assert.equal(call('layout',4,bits),BigInt(want),String(bits))
}
for(const [bits,linux,have,want] of [[1,true,true,one],[4,true,true,two],[8,false,true,three],[8,false,false,one],[8,true,false,0n]]) {
  assert.equal(call('priority',8,bits,linux,one,2000n,1000n,have,three),want)
}
const proj=zero(12)
const projection=slice([0n,0n,one,two,one,0n,4096n,1n,two,one,two,1n],8)
assert.equal(call('project_rows',4,projection,proj),0n)
assert.deepEqual(Array.from({length:12},(_,i)=>word(proj,i)),[0n,two,two,one,0n,0n,three,0n,0n,1n,one,one])
assert.equal(call('project_rows',4,projection,zero(11)),3n)
for(const row of [[32768n,0n,0n,0n,0n,0n],[0n,2n,0n,0n,0n,0n],[0n,0n,0n,0n,0n,3n],[0n]]) {
  assert.equal(call('project_rows',4,slice(row,8),proj),1n)
}
const parts=slice([1n,nil,nil],8)
for(const [p,room,n,status] of [[parts,25,64,0n],[parts,24,64,3n],[parts,25,63,3n],[zero(2),25,64,1n],[slice([2n,nil,nil],8),32,64,1n]]) {
  assert.equal(call('directory',4,p,text('x'),zero(room,1),zero(n,1)),status)
  assert.equal(word(parts,1),nil)
  assert.equal(word(parts,2),nil)
}
const a='["a",null,1,2]\n', b='["b","",0,2]\n'
for (const [prev,next,n] of [['','',0],[a,a+b,0],[a,b,1],[a+b,a,2],[a,a.trimEnd(),0]]) {
  assert.equal(call('prefix',4,text(prev),text(next),zero(2,4)),BigInt(n))
}
for (const both of [false,true]) {
  const failures=zero(30)
  assert.equal(call('conflicts',4,text(b),text(b+a),text(b+a+b),text(b+a+b+a+b),both,
    zero(300,1),zero(60),zero(36),failures),both?1n:2n)
  assert.equal(word(failures),2n)
  assert.equal(word(failures,1),4n)
}
const input=Buffer.alloc(35)
input.write('abr',32)
for(let i=0;i<3;i++)input.writeBigUInt64LE((32n+BigInt(i))<<32n|1n,8+8*i)
for (const action of [0,1,2,3]){
  input[0]=action
  const state=zero(18), buf=zero(600,1), args=slice(input,1)
  const step=(a,reply=[],mem=buf)=>call('step',4,a,1,args,state,mem,slice(reply,8))
  const op=(action&1)?1n:6n
  assert.equal(step(0,[],zero(0,1)),op)
  assert.equal(step(1,[2n,0n,0n,0n,0n,0n]),op)
  assert.equal(word(state,1),1n)
  if(action&1) {
    assert.equal(step(1,[1n,0n,0n,0n,0n,0n]),20n)
    assert.equal(unpack(buf,word(state,8)),'git\0ls-tree\0-z\0r\0--\0a\0b')
    const listing='120000 blob ef\ta\0'+'100755 blob ef\tb\0'
    bytes.write(listing,ptr(buf)+Number(word(state,9)))
    assert.equal(step(1,[2n,0n,0n,0n,0n,BigInt(listing.length)]),20n)
    assert.equal(unpack(buf,word(state,8)),'git\0show\0r:b')
    assert.equal(step(1,[3n,42n,0n,0n,0n,0n]),0n)
    assert.equal(word(state,12),42n)
    assert.equal(word(state,16),2n)
  } else {
    assert.equal(step(1,[1n,1n,0n,0n,0n,0n]),6n)
    assert.equal(step(2),0n)
    assert.equal(word(state,11),2n)
    assert.equal(step(1),0n)
  }
}
function catalog(ids,capacity,status) {
  const unit = [0n,nil,0n,...Array(9).fill(nil),1n,0n,0n,0n,nil,one,0n,0n,0n,0n,0n,0n,1n,4n,2n,0n]
  const w=slice([2n,0n,0n,1n,0n,...unit,...unit,1n],8)
  const j=zero(9)
  const code=call('jobs',4,w,text('build-directory'),slice([BigInt(ids.length),0n,1n,two],8),
    slice(ids,4),slice([1n,2n,3n],8),15n,j,zero(capacity),zero(2),zero(6,4))
  assert.equal(code,BigInt(status))
  if(status!==0)return
  assert.equal(word(j,0),ids.length?one:two)
  assert.equal(word(j,1),ids.length?1n:0n)
  assert.equal(word(j,7),BigInt(ids.length))
}
catalog([],0,0)
catalog([0],1,0)
catalog([0,1],2,0)
catalog([0,1],1,3)
catalog([1,0],2,1)
catalog([1,1],2,1)
catalog([2],1,1)
