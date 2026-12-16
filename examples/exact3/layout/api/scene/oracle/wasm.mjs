import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const [path, file] = process.argv.slice(2)
const {instance} = await WebAssembly.instantiate(readFileSync(path))
const k = instance.exports
k.memory.grow(512)
const memory = k.memory.buffer
const base = k.__heap_base.value
let cursor
function words(input) {
  const size = typeof input === 'number' ? input : input.length
  const p = cursor
  cursor += 8 + size * 8
  new Uint32Array(memory, p, 2).set([p+8, size])
  const array = new BigUint64Array(memory, p+8, size)
  if (typeof input === 'number') array.fill(0n)
  else array.set(input.map(BigInt))
  return {p,array}
}
function call(name,...args) {
  new BigUint64Array(memory,base,1)[0]=0n
  const status=k["laser_la_"+name](...args.map(a => a.p ?? a),base)
  assert.equal(status,0,name)
  return Number(new BigUint64Array(memory,base,1)[0])
}
function bytes(name,want,...args) {
  const p = cursor
  new Uint32Array(memory,p,2).set([p+8,want.length])
  const target=new Uint8Array(memory,p+8,want.length+1)
  target.fill(0xcd)
  assert.equal(call(name,...args,p),want.length,name)
  assert.equal(target[want.length],0xcd)
  assert.deepEqual(Array.from(target.subarray(0,-1)),want,name)
}
function canonical([_,root,refs,data,expected,want]) {
  const n=refs.length/7
  const buffer=words(data), table=words(6+10*n)
  assert.equal(call("canonicalize_fragment_tree",root,words(refs),buffer,words(n),words(n),table,words(20*n)),1)
  const t=table.array, d=buffer.array
  const actual=[t[0]]
  for (let domain=0;domain<5;domain++){
    const count=t[domain+1]
    actual.push(count)
    for (let i=0;i<count;i++){
      const offset=Number(t[6+domain*n*2+i])
      if (domain===4) actual.push(d[offset+1])
      actual.push(...d.subarray(offset+2,offset+2+Number(d[offset+1])))
    }
  }
  assert.deepEqual(actual,expected.map(BigInt))
  bytes("canonical_tree_to_bytes",want,words(actual))
}
function diff([_,old,root,cost,rows,edges,want]){
  const n=edges.length/3+2
  const s=words(22), ops=words(n*88)
  call("scene_job",s,0,old,root)
  // The fixed-loan protocol needs the whole page pool up front. Bound it
  // as the K replay does (page_words in oracle/replay.py), capped alike.
  let bound=257
  for(let i=0;i<rows.length;i+=26){
    const at=Number(BigInt(rows[i])&255n)
    let cap=1
    while(cap<=at) cap*=2
    bound+=2*cap+1
  }
  const pool=Math.min(bound,262144)
  const args=[s,words(rows),words(edges),words(0),words(n*4),words(81+n*16),words(pool),words(n*8),words(n*2),ops,words(n*2)]
  for(let i=0;i<=cost+1;i++){
    s.array[12]=BigInt(i!==0)
    s.array[13]=0n
    assert.equal(call("scene_poll",...args),Number(i===cost))
    assert.equal(s.array[13],BigInt(i>0 && i<=cost))
    assert.equal(s.array[12],BigInt(i>cost))
  }
  new Uint32Array(memory,ops.p,2)[1]=Number(s.array[7])*22
  const baseId=old===4294967295 ? 0n : 4294967296n+BigInt(old)
  bytes("layout_receipt_to_bytes",want,baseId,root,ops)
}
let checked=0
for(const [i,v] of JSON.parse(readFileSync(file,"utf8")).entries()){
  cursor=base+8
  try {
    if(v[0]===0) canonical(v)
    else if(v[0]===1) diff(v)
    else if(v[0]===2) bytes("line_record_encode_into",v[2],words(v[1]))
    else continue
    checked++
  } catch(e) {console.error("case",i);throw e}
}
console.log(checked)
