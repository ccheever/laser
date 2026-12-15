import {record} from "./pack.mjs"
import {writeFileSync} from "node:fs"
const rows=[]
import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const open=async path=>{
  const w=(await WebAssembly.instantiate(readFileSync(path),{})).instance.exports
  if(w.seed)w.seed(Number(process.env.WM_FAULT))
  return w
}
const ref=await open(process.argv[2]), k=await open(process.argv[3])
let seen=new Set(), calls=0, words=0
const values=(w,ptr,n)=>Array.from(new BigUint64Array(w.memory.buffer,ptr,n),x=>x.toString(16))
function apply(w,op,a){
  if(op==="m_in"){
    const bytes=new TextEncoder().encode(a[0])
    const p=w.m_in(bytes.length)
    const b=new Uint8Array(w.memory.buffer,p,bytes.length)
    assert(b.every(v=>v===0))
    b.set(bytes)
    return bytes.length
  }
  if(op==="m_in_f64"){
    const p=w.m_in_f64(a.length)
    if(!p) return false
    const b=new Float64Array(w.memory.buffer,p,a.length)
    assert(b.every(v=>v===0))
    b.set(a)
    return true
  }
  const r=w[op](...a)
  if(op==="m_lower") return values(w,w.m_out(),r)
  if(op==="m_out") return values(w,r,a[0])
  if(op==="m_gp_events_out") return values(w,r,w.m_gp_events())
  return r
}
function equalWord(actual,expected,label,number=true){
  if(actual===expected)return
  const nan=x=>(x & 0x7fffffffffffffffn)>0x7ff0000000000000n
  if(number && nan(actual) && nan(expected))return
  assert.equal(actual,expected,label)
}
function call(op,...a){
  const exp=apply(ref,op,a),result=apply(k,op,a)
  rows.push(record(op,a,exp))
  seen.add(op)
  calls++
  if(Array.isArray(exp)){
    words+=exp.length
    assert.equal(result.length,exp.length,op+" "+a)
    exp.forEach((v,i)=>equalWord(BigInt("0x"+result[i]),BigInt("0x"+v),op+" "+a+" word "+i))
  }else assert.equal(result,exp,op+" "+a)
  return exp
}
function scratch(){
  for(let i=0;i<5;i++)call("m_scratch",i)
}
function events(){
  call("m_gp_events")
  call("m_gp_events_out")
}
const obs=(n,t,x=0)=>call("m_observe",n,x,0,0,0,1,0,1,0,0,0,t)
const transitions=(n,t)=>call("m_transitions",n,call("m_in",t))
const dsl=(n,t)=>call("m_gp_register_dsl",n,call("m_in",t))
const pointer=(id,p,x,y,t,n=0)=>{call("m_gp_pointer",id,p,x,y,t,x,Infinity,n);events()}
for(let i=0;i<6;i++)call("m_gesture",i)
call("m_settle")
call("m_lower",0)
// Adjacent representable values in the unsigned high half are distinct.
const high=2**63
transitions(high,"opacity -exact-spring(180, 12, 1)")
for(const opacity of [0,1])call("m_observe",high,0,0,0,0,1,0,opacity,0,0,0,0)
call("m_remove",high+2048)
assert(call("m_lower",0).length>0)
call("m_remove",high)
call("m_in_f64",...Array(65).fill(1))
call("m_in_f64",...Array(64).fill(1))
call("m_gp_register_detents",9,0,65,.2)
call("m_gp_register_detents",9,0,0,.2)
call("m_gp_register_detents",9,5,1,.2)
call("m_gp_register_swipe",9,3,64,.2,0,0)
call("m_gp_register_swipe",9,2,64,.0009,0,0)
call("m_gp_register_dsl",9,80)
call("m_gp_register_photo_transform",9,0,0,0,3)
for(const n of [NaN,Infinity,-1,1.5,2**53]){
  call("m_gp_touch_action",n);call("m_gp_cancel_node",n);call("m_gp_register_photo_drag",n)
}
for(const t of ["","unset","none","all 0s","translate bogus","translate -exact-spring(0, 0, 1)","translate -exact-spring() 1s","scale -exact-spring() 0s -1ms","translate -exact-spring(180, 12, 1)"])transitions(9,t)
obs(9,0);obs(9,.1,100)
call("m_lower",.1)
call("m_out",7)
call("m_lower",.11)
call("m_settle")
call("m_set_visible",9,0);call("m_set_still",1);call("m_set_still",0)
call("m_observe_cause",9,20,0,0,0,1,0,1,1,4,0,1,.12)
call("m_lower",.12)
call("m_begin",9,5,0,0,.12)
call("m_begin",9,1,1,1,.12)
let serial=call("m_begin",9,0,3,4,.13)
scratch()
call("m_held",serial);scratch()
call("m_track",serial,6,8,.14)
call("m_update",serial,20,40,.15)
call("m_measured",serial,.15);scratch()
call("m_end",serial,NaN,0,0,.15)
call("m_end",serial,0,0,2,.15)
call("m_end",serial,0,0,1,.15)
call("m_held",serial)
call("m_lower",.15)
serial=call("m_pair_begin",9,11,22,1.2,.17)
scratch()
call("m_pair_update",serial,70,20,2,.19)
call("m_end",serial,0,0,1,.2)
call("m_pair_update",serial,0,0,1,.21)
call("m_end",serial+1,0,0,1,.22)
call("m_height",7,80,.22)
call("m_unheight",7);call("m_unheight",7)
call("m_remove",9)
for(let i=0;i<21;i++)call("m_pan_sample",42,+(i===0),i,50-i,i*5)
call("m_pan_release",42,100);scratch()
call("m_pan_release",42,100);scratch()
call("m_pan_sample",3,1,6,3,0);call("m_pan_release",4,15);scratch()
obs(7,.25)
transitions(7,"translate -exact-spring(180, 12, 1)")
const pid=dsl(7,"detents(translate, 0, 300, 600, resistance=0.2)")
call("m_gp_touch_action",7)
call("m_in_f64",NaN)
pointer(1,0,50,0,.26,1)
call("m_in_f64",7)
pointer(1,0,50,0,.26,2)
pointer(1,0,50,0,.26,1)
pointer(1,1,50,16,.27)
pointer(1,1,50,330,.3)
pointer(1,2,50,330,.32)
call("m_lower",.32);events()
call("m_gp_remove",0);events()
pointer(1,6,50,0,.33)
call("m_gp_advance",.34);call("m_gp_advance",.01);call("m_gp_next_deadline")
call("m_gp_remove",pid)
call("m_in_f64",0,300)
call("m_gp_register_detents",7,0,2,.2)
call("m_in_f64",7)
pointer(2,0,25,80,.35,1)
pointer(2,1,25,100,.37)
call("m_gp_cancel_pointer",2);events()
call("m_gp_cancel_node",7);events()
obs(8,.4)
call("m_gp_register_swipe",8,0,64,.2,0,0)
call("m_in_f64",8)
pointer(3,0,40,50,.41,1)
pointer(3,1,55,50,.42)
pointer(3,1,170,50,.43)
pointer(3,2,170,50,.44)
call("m_gp_register_photo_transform",10,0,0,1,4)
call("m_gp_register_photo_drag",11)
call("m_gp_touch_action",10)
call("m_gp_touch_action",11)
for(const [node,clause] of [
  [20,"photo-transform(min-scale=0.6, max-scale=3.0); tap(taps=2); simultaneous(0, 1)"],
  [21,"long-press(duration=0.35); pan; sequence(0, 1)"],
  [22,"height-drag(min=64, max=124, detents=64 124)"],
  [23,"detents(translate, -220, -110, 0, resistance=0.2, scroll=handoff)"]
]){
  const t=node-19
  obs(node,t)
  if(node===22)call("m_height",node,64,t)
  dsl(node,clause)
  call("m_gp_touch_action",node)
  call("m_in_f64",node)
  pointer(node,0,40,40,t,1)
  call("m_gp_next_deadline")
  if(node===21){call("m_gp_advance",t+.35);events()}
  const vertical=node>=22
  pointer(node,1,vertical?40:120,vertical?0:40,t+.40)
  pointer(node,1,vertical?40:150,vertical?-40:60,t+.42)
  pointer(node,2,vertical?40:160,vertical?-40:40,t+.44)
  if(node===20){
    for(let i=0;i<2;i++){
      pointer(100+i,0,40,40,t+.50+i*.10,1)
      pointer(100+i,2,40,40,t+.51+i*.10)
      call("m_gp_next_deadline")
    }
  }
  call("m_gp_cancel_node",node);events()
}
// A refused sample must leave the clock and the pending input intact.
for(const [x,y,t,l,r] of [[NaN,0,9,0,0],[1,Infinity,9,0,0],[1,2,NaN,0,0],[1,2,9,-1,0],[1,2,9,1,NaN]]){
  call("m_gp_pointer",27,0,x,y,t,l,r,0)
  events()
}
call("m_gp_advance",5)
for(const clause of ["tap","tap(taps=2)","long-press","pan","pan(x)","pan(y)","pan(x, scroll=block)",
    "pan(y, scroll=yield)","tap(scroll=block)","tap(taps=2, scroll=yield)","height-drag",
    "tap(taps=2); bad","Tap","tap(taps=5)","tap; pan(y); sequence(0, 3)","pan(x); pan(y)"]){
  dsl(23,clause)
  call("m_gp_touch_action",23)
  call("m_gp_cancel_node",23)
}
call("m_gp_advance",Infinity)
call("m_gp_advance",5)
call("m_in_f64",1,2)
call("m_gp_register_detents",23,0,3,.2)
call("m_gp_register_detents",23,0,2,NaN)
call("m_gp_register_swipe",23,0,NaN,.2,0,0)
call("m_gp_register_photo_transform",23,0,0,2,1)
call("m_gp_cancel_node",23)
// Transition parser and declaration limit, including Unicode trimming.
for (const clause of ["\u2003unset\u2003","none 20ms","translate 300ms steps(2, jump-none)",
    "all 1s linear(0, .5 25% 50%, 1)", "height 2s steps(1, jump-none)",
    "scale 2s cubic-bezier(0.1, 0, 0.9, 1)", "scale 2s cubic-bezier(1.1, 0, 0.9, 1)",
    "scale 10ms,".repeat(7)+"all 0s","scale 10ms,".repeat(8)+"all 0s"]){
  transitions(23,clause)
}
for (const clause of ["pinch","rotate","tap; pan; exclusive(0, 1)","tap; pan; require-failure(0, 1)",
    "pan; tap; sequence(0, 1, gap=0.1)","pan(pointers=2)","pan(vertical, pointers=1..2)",
    "pan(pointers=0)","pan(pointers=2..1)","pan(pointers=17)","tap(taps=255)","tap(taps=256)",
    "tap, pan, simultaneous(0, 1)","tap; pan; simultaneous(0,1); exclusive(1,0)",
    "tap; pan; sequence(0,1); sequence(1,0)","tap; pan; require-failure(0,1); sequence(0,1)",
    "tap; pan; sequence(0,1,gap=0)","long-press(duration=-1)","pinch(min-delta=-0.1)",
    "rotate(min-deg=-2)","pinch(scroll=yield)","rotate(scroll=directional)"]){
  dsl(23,clause)
  call("m_gp_touch_action",23)
  call("m_gp_cancel_node",23)
}
let clock=6
for(const type of ["photo","drag","pinch","rotate","turn"]) {
  const n=23
  call("m_remove",n)
  obs(n,clock)
  if(type==="photo"||type==="turn")call("m_gp_register_photo_transform",n,0,0,1,4)
  else if(type==="drag")call("m_gp_register_photo_drag",n)
  else dsl(n,type)
  call("m_in_f64",n)
  const steps=type==="turn" ? [[1,0,40],[2,0,80],[2,1,80,60],[2,1,80,100],[2,2,80,100],[1,2,40]]
    : [[1,0,40],[2,0,80],[2,1,120],[2,1,160],[2,2,160],[1,1,50],[1,2,50]]
  for (const [i,[id,ph,x,y=20]] of steps.entries()){
    pointer(id,ph,x,y,clock+i*.01,ph===0?1:0)
  }
  call("m_gp_cancel_node",n)
  clock++
}
for (const clause of ["tap; pan; exclusive(0, 1)", "tap; pan; require-failure(0, 1)",
    "tap; pan; require-failure(1, 0)","pan; tap; sequence(0, 1, gap=0.1)",
    "pan; pan; exclusive(1,0)","pan; pan; simultaneous(0,1)"]) {
  const n=23
  call("m_remove",n)
  obs(n,clock)
  dsl(n,clause)
  call("m_in_f64",n)
  for(const [i,[id,ph,x]] of [[1,0,40],[1,1,55],[1,1,100],[1,2,100],[2,0,40],[2,2,40]].entries()){
    pointer(id,ph,x,20,clock+i*.01,ph===0?1:0)
    call("m_gp_next_deadline")
  }
  call("m_gp_cancel_node",n)
  clock++
}
// Oversized transition text traps in the Rust ABI. Discard both instances.
let traps=0
for(const path of process.argv.slice(2,4)){
  const fresh=await open(path)
  fresh.m_in(5)
  fresh.m_in(1)
  assert.throws(()=>fresh.m_transitions(23,2),WebAssembly.RuntimeError)
  traps++
}
const names=Object.keys(ref).filter(x=>x.startsWith('m_'))
assert.deepEqual(names.sort(),[...seen].sort())
console.log(JSON.stringify({exports:names.length,calls,words,trap_pairs:traps/2}))
// Use a fresh instance so growing the trace scratch cannot overlap any
// host buffer from the preceding JS calls. Wasm passes slice pairs by address.
const w=await open(process.argv[3])
const base=w.memory.grow(8)*65536
const U=new Uint32Array(w.memory.buffer,base)
const S=new BigUint64Array(w.memory.buffer,base+64,16384)
const A=new BigUint64Array(w.memory.buffer,base+132000,192)
const B=new BigUint64Array(w.memory.buffer,base+140000,32768)
const T=new Uint8Array(w.memory.buffer,base+134000,4096)
let serialCursor=1n
for(const [i,line] of readFileSync("oracle/trace.txt","utf8").trimEnd().split("\n").entries()){
  const [meta,words]=line.split("|")
  const [n,m,text]=meta.split(" ")
  const values=words.trim().split(" ").map(x=>BigInt("0x"+x))
  if(w.seed)S[120]=BigInt(process.env.WM_FAULT)
  A.set(values.slice(0,+n))
  T.set(Buffer.from(text,"hex"))
  U.set([S.byteOffset,S.length,A.byteOffset,+n,T.byteOffset,text.length/2,B.byteOffset,B.length,base+404000,2048])
  assert.equal(w.laser_wm_call(base,base+8,base+16,base+24,base+32,base+40),0)
  if(A[0]===0n) S[1]=serialCursor
  serialCursor=S[1]
  assert.equal(U[10],+m,'length at row '+i)
  const op=Number(A[0])
  for(let j=0;j<+m;j++){
    const number=(op===10 && j>=2) || (op===11 && j>=3) ||
      ([15,18,19,21,22,23,35].includes(op) && j>0) ||
      (op>=33 && op<=37 && j>0 && (j-1)%12>=6)
    equalWord(B[j],values[+n+j],'row '+i+' word '+j,number)
  }
}
if(process.argv[4])writeFileSync(process.argv[4],rows.map(r=>JSON.stringify(r)).join("\n")+"\n")
