import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

async function module(path, lengths){
  const w=(await WebAssembly.instantiate(readFileSync(path),{})).instance.exports
  const p=w.memory.grow(18)*65536
  const ptr=new Uint32Array(w.memory.buffer,p,32)
  let start=p+128
  const arrays=lengths.map((len,i)=>{
    const C=len<0?Uint8Array:BigUint64Array
    const a=new C(w.memory.buffer,start,Math.abs(len))
    start+=a.byteLength
    ptr.set([a.byteOffset,a.length],i*2)
    return a
  })
  return {w,p,ptr,arrays}
}
const caller=await module(process.argv[2],[128,10,17,-512,64,9216,32768,32768,2048])
const engine=await module(process.argv[3],[32768,80,-512,32768,2048])
const [s,m,a,text,hits,events,ops,reply]=caller.arrays
const [state,args,t,b]=engine.arrays
const ret=new BigUint64Array(caller.w.memory.buffer,caller.p+72,1)
assert.equal(caller.w.laser_test_wm_browser_loans(caller.p+80),0)
assert.equal(caller.ptr[20],0)
function invoke(){
  const p=caller.p
  assert.equal(caller.w.laser_wm_abi(p,p+8,p+16,p+24,p+32,p+40,p+48,p+56,p+64,p+72),0)
  return ret[0]
}
function send(){
  s[0]=0n
  s[57]=state[57]
  const result=invoke()
  if(!s[0])return result
  assert.equal(result,0xffffffffffffffffn)
  args.set(s.subarray(8,88))
  t.set(text)
  engine.ptr[5]=Number(s[3])
  const p=engine.p
  if(!state[1])state[1]=1n
  assert.equal(engine.w.laser_wm_call(p,p+8,p+16,p+24,p+32,p+40),0)
  const n=engine.ptr[10]
  assert(n>0 && n<=b.length)
  s[0]=2n
  s[2]=BigInt(n)
  ;(args[0]===18n?ops:reply).set(b.subarray(0,n))
  return invoke()
}
const hex=x=>BigInt('0x'+x)
const rows=readFileSync('oracle/wasm.jsonl','utf8').trimEnd().split('\n')
for(const [i,line] of rows.entries()){
  const [bytes,raw,answer,response]=JSON.parse(line)
  a.set(raw.slice(0,17).map(hex))
  const op=Number(a[0])
  if(op!==45 && op!==46){
    const value=send()
    if(answer!=='-1')assert.equal(value,hex(answer),'row '+i)
  }
  if(op===40){
    assert(text.subarray(0,Number(a[1])).every(x=>!x))
    text.set(Buffer.from(bytes,'hex'))
  }
  if(op===41 && raw.length>17){
    assert(hits.subarray(0,Number(a[1])).every(x=>!x))
    hits.set(raw.slice(17).map(hex))
  }
  if(response.length){
    const output=op===46?events:ops.subarray(1)
    response.forEach((v,j)=>assert.equal(output[j],hex(v),'row '+i+' word '+j))
  }
}
console.log(rows.length+' ABI vectors passed')
