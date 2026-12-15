const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([word,queries,reads,result], fault='') {
  const name=Buffer.from(word)
  const size=queries.reduce((sum,[,v])=>sum+(v?.length??0),name.length+1)
  const input=ptr+8,state=input+8+Math.ceil(name.length/8)*8
  const reply=state+8+18*8,dst=reply+8+6*8
  const extra=dst+9+size-api.memory.buffer.byteLength
  if(extra>0) api.memory.grow(Math.ceil(extra/65536))
  const b=Buffer.from(api.memory.buffer)
  for(const [at,n] of [[input,name.length],[state,18],[reply,6],[dst,0]]) {
    b.writeUInt32LE(at+8,at)
    b.writeUInt32LE(n,at+4)
  }
  name.copy(b,input+8)
  const s=new BigUint64Array(b.buffer,state+8,18)
  const r=new BigUint64Array(b.buffer,reply+8,6)
  s.fill(11n)
  r.fill(0n)
  b.fill(0xcc,dst+8,dst+9+size)
  function call(action,operation=2) {
    assert.equal(api.laser_lo_units_covered_step(action,operation,input,state,dst,reply,ptr),0)
    return b.readUInt32LE(ptr)
  }
  b.writeUInt32LE(17,state+4)
  assert.equal(call(0),0xffffffff)
  b.writeUInt32LE(18,state+4)
  assert.equal(call(0,3),0)
  assert.equal(s[11],1n)
  assert.equal(s[15],1n)
  s.fill(11n)
  let op=call(0)
  for(const slot of [5,12,15,16,17]) assert.equal(s[slot],0n)
  let i=0,j=0,pending=null,err=0
  for(let n=0;n<=6;n++) {
    assert.equal(s[13],BigInt(n))
    if(!op) {
      assert.equal(call(1),0)
      assert.equal(s[14],0n)
      assert.equal(b[dst+8+size],0xcc)
      if(err) {
        assert.equal(s[11],1n)
        assert.equal(s[15],BigInt(err))
        return
      }
      assert.equal(i,queries.length)
      assert.equal(j,reads.length)
      assert.equal(s[11],result===null?1n:0n)
      assert.equal(s[12],BigInt(result?.length??0))
      if(result!==null) {
        assert.equal(s[10],s[12])
        assert.equal(s[15],0n)
        const start=dst+8+Number(s[9])
        assert.deepEqual(b.subarray(start,start+result.length),Buffer.from(result))
      } else {
        if(queries.some(([,v])=>v===null)) assert.equal(s[15],9n)
        else if(word.startsWith('/') || word.split('/').includes('..')) assert.equal(s[15],5n)
        else if(reads.some(([,ok])=>!ok)) assert.equal(s[15],6n)
        else assert.equal(s[15],7n)
      }
      return
    }
    assert.equal(Number(s[0]),op)
    assert.equal(s[1],BigInt(n+1))
    assert.equal(s[2],0n)
    assert.equal(s[3],1n)
    assert.equal(s[4],BigInt(n+1))
    assert.equal(s[11],op===1?3n:4n)
    assert.equal(s[14],BigInt(name.length))
    if(fault==='cancel' && n===2) {
      assert.equal(call(2),0)
      assert.equal(s[11],2n)
      assert.equal(s[15],0n)
      return
    }
    r.set([s[1],0n,0n,s[2],s[3],0n])
    const copy=Array.from(s)
    for(const slot of [0,3,4]) {
      r[slot]++
      assert.equal(call(1),op)
      assert.deepEqual(Array.from(s),copy)
      r[slot]--
    }
    b.writeUInt32LE(5,reply+4)
    assert.equal(call(1),op)
    b.writeUInt32LE(6,reply+4)
    assert.equal(call(3),op)
    assert.deepEqual(Array.from(s),copy)
    const at=dst+8+Number(s[7])
    const data=b.subarray(at,at+Number(s[8]))
    if(op===1) {
      assert.equal(s[7],0n)
      assert.equal(s[8],0n)
    } else {
      assert.equal(s[9],0n)
      assert.equal(s[10],0n)
    }
    if(op===37) {
      if(i===0) assert.equal(s[7],0n)
      assert.equal(s[8],s[6])
      assert(i<queries.length)
      const [path,answer]=queries[i++]
      assert.deepEqual(data,Buffer.from(path??[]))
      if(answer===null) {
        r[2]=9n
      } else {
        pending=Buffer.from(answer)
        r[5]=BigInt(pending.length)
      }
      if(fault==='limit') {
        r[5]=0xfffffffen
        assert.equal(call(1),1)
        assert.equal(s[6],0xffffffffn)
        return
      }
      if(fault==='empty') { r[5]=0n; err=2 }
      if(fault==='huge') { r[5]=0x100000000n; err=2 }
      if(fault==='max64') { r[5]=0xffffffffffffffffn; err=2 }
      if(fault==='overflow') { r[5]=0xffffffffn; err=2 }
    } else if(op===1) {
      assert.equal(Number(s[10]),pending.length)
      assert.equal(Number(s[9]),i===1?0:queries[0][1].length)
      assert.equal(Number(s[6]),Number(s[9]+s[10])+name.length+(i===1?1:0))
      const need=Number(s[6])
      assert(need<=size)
      b.writeUInt32LE(need,dst+4)
      pending.copy(b,dst+8+Number(s[9]))
      r[5]=s[10]
      if(fault==='short') { b.writeUInt32LE(need-1,dst+4);err=3 }
      if(fault==='partial') { r[5]--;err=3 }
      if(fault==='relative') { b[dst+8]=97;err=4 }
    } else {
      assert.equal(op,20)
      assert.equal(s[8],s[6])
      assert(j<reads.length)
      const [path,ok]=reads[j++]
      assert.deepEqual(data,Buffer.from(path))
      r[1]=BigInt(ok)
    }
    if(fault==='error'+n) { r[2]=71n;err=71 }
    op=call(1)
  }
  assert.fail('unterminated')
}
let count=0
for(const file of process.argv.slice(3)) {
  for(const line of fs.readFileSync(file,'utf8').trim().split('\n')) {
    const row=JSON.parse(line)
    check(row)
    if(!count) {
      assert.equal(row[2].length,2)
      for(const ctrl of ['cancel','limit','empty','huge','max64','overflow','short','partial','relative',
                         'error0','error1','error2','error3','error4','error5']) check(row,ctrl)
    }
    count++
  }
}
assert(count>0)
console.log(count)
