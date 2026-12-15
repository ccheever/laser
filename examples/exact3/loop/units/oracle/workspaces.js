const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536

function trial([root,trace,commands,mask,error],fault='') {
  const size=2048+Buffer.byteLength(error || '')+root.length*4
  const room=ptr+size-api.memory.buffer.byteLength
  if (room>0) api.memory.grow(Math.ceil(room/65536))
  const b=Buffer.from(api.memory.buffer)
  const state=ptr+8, reply=state+176, input=reply+56
  const slab=input+8+8*Math.ceil(root.length/8)
  const s=i=>Number(b.readBigUInt64LE(state+8+8*i))
  const r=(i,n)=>b.writeBigUInt64LE(BigInt(n),reply+8+8*i)
  function view(p,n) {
    b.writeUInt32LE(p+8,p)
    b.writeUInt32LE(n,p+4)
  }
  view(state,21);view(reply,6);view(input,root.length);view(slab,0)
  Buffer.from(root).copy(b,input+8)
  b.fill(33,state+8,state+176)
  function step(action,operation=1) {
    assert.equal(api.laser_lo_units_workspace_step(action,operation,input,state,slab,reply,ptr),0)
    return b.readUInt32LE(ptr)
  }
  view(state,20)
  assert.equal(step(0),0xffffffff)
  view(state,21)
  assert.equal(step(0,0),0)
  assert.equal(s(15),4)
  function empty(code) {
    for(const i of [7,8,9,10,12,14]) assert.equal(s(i),0)
    assert.equal(s(15),code)
  }
  empty(4)
  view(input,0)
  assert.equal(step(0),0)
  empty(4)
  view(input,root.length)
  b[input+8]=120
  assert.equal(step(0),0)
  empty(4)
  b[input+8]=47
  b.fill(33,state+8,state+176)
  let op=step(0), cached=Buffer.alloc(0), paths=0,loads=0
  assert.equal(s(20),0)
  for(let turn=0;turn<=10;turn++){
    assert.equal(s(0),op)
    assert.equal(s(13),turn)
    if(!op){
      assert.equal(s(7),0)
      assert.equal(s(8),0)
      if(error===null) empty(0)
      assert.equal(paths,trace.length)
      assert.equal(loads,commands.length)
      assert.equal(s(16),mask)
      assert.equal(s(11),Number(error!==null))
      assert.equal(s(14),0)
      assert.equal(s(10),s(12))
      assert.equal(b.toString('utf8',slab+8+s(9),slab+8+s(9)+s(12)),error || '')
      assert.equal(s(15),error===null ? 0 : /^(budget-exceeded|interrupted|machine-limit:)/.test(error) ? 3 : 2)
      const done=Buffer.from(b.subarray(state,state+176))
      assert.equal(step(1),0)
      assert.deepEqual(b.subarray(state,state+176),done)
      return
    }
    assert.equal(s(1),turn+1)
    assert.equal(s(3),1)
    assert.equal(s(11),op===1?3:4)
    assert.equal(s(2),s(17))
    assert.equal(s(14),2-s(17))
    assert.equal(s(18),root.length)
    assert.equal(s(5),0)
    assert.equal(s(7),0)
    const saved=Buffer.from(b.subarray(state,state+176))
    if(fault==='cancel'){
      assert.equal(step(2),0)
      assert.equal(s(11),2)
      empty(0)
      return
    }
    for(const j of [0,3,4]){
      r(0,s(1)); r(3,s(2)); r(4,s(3))
      r(j,[s(1),0,0,s(2),s(3)][j]+1)
      assert.equal(step(1),op)
      assert.deepEqual(b.subarray(state,state+176),saved)
    }
    r(0,s(1));r(1,0);r(2,0);r(3,s(2));r(4,s(3));r(5,0)
    view(reply,5);assert.equal(step(1),op);view(reply,6)
    assert.equal(step(3),op)
    assert.deepEqual(b.subarray(state,state+176),saved)
    const bytes=slab+8, arg=b.subarray(bytes+s(7),bytes+s(7)+s(8))
    if(op===1){
      assert.equal(s(7),0);assert.equal(s(8),0)
      assert.equal(s(10),cached.length)
      if(s(4)===1) assert.equal(s(9),0)
      if(s(4)===3) assert.equal(s(9),s(19))
      assert.equal(s(6),128+(s(4)===1 ? root.length : cached.length+(s(4)===3 ? s(19) : 0)))
      view(slab,s(6))
      cached.copy(b,bytes+s(9))
      r(5,cached.length)
      cached=Buffer.alloc(0)
      if(fault){
        if(fault==='short') view(slab,s(6)-1)
        if(fault==='size') r(5,s(10)+1)
        if(fault==='error') r(2,1)
        assert.equal(step(1),0)
        assert.equal(s(11),1)
        empty(1)
        return
      }
    }else{
      assert.equal(s(9),0);assert.equal(s(10),0)
      assert.equal(s(8),s(6))
      if(op===37){
        assert.equal(s(4),2)
        for(const [delta,expected] of [[0,1],[1,0]]){
          r(5,0xffffffff-s(19)-128+delta)
          assert.equal(step(1),expected)
          if(expected) assert.equal(s(6),0xffffffff)
          else empty(1)
          saved.copy(b,state)
        }
        assert.equal(s(2),paths)
        const [path,code,value]=trace[paths++]
        assert.deepEqual(arg,Buffer.from(path))
        cached=Buffer.from(value)
        r(2,code);r(5,cached.length)
      }else{
        assert.equal(op,20);assert.equal(s(4),4)
        for(const [length,expected] of [[0xffffffff,0],[0x100000000,1]]){
          r(5,length)
          step(1)
          assert.equal(s(15),expected)
          saved.copy(b,state)
        }
        const [pos,argv,reason]=commands[loads++]
        assert.equal(pos,s(2))
        assert.deepEqual(arg,Buffer.from(argv))
        cached=Buffer.from(reason || '')
        r(2,Number(reason!==null));r(5,cached.length)
      }
    }
    op=step(1)
  }
  assert.fail('workspace loop failed to terminate')
}
let count=0
for(const file of process.argv.slice(3)){
  for(const line of fs.readFileSync(file,'utf8').split('\n').filter(Boolean)){
    const row=JSON.parse(line)
    trial(row)
    if(count===0) for(const fault of ['short','size','error','cancel']) trial(row,fault)
    count++
  }
}
assert(count>0)
console.log(count)
