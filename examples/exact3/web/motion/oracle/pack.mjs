// Normalize pointer results to the contents of the borrowed output. Preserve
// the original stock return values before comparison with the K instance.
const scratch=new DataView(new ArrayBuffer(8))
const f=x=>{scratch.setFloat64(0,x);return scratch.getBigUint64(0)}
const pack={
  m_in:t=>[40,new TextEncoder().encode(t).length],
  m_out:()=>[45], m_scratch:i=>[42,i], m_transitions:(n,l)=>[1,f(n),l],
  m_observe_cause:(n,x,y,px,py,s,r,o,sup,vx,vy,c,t)=>[2,f(n),f(t),0,f(x),f(y),f(px),f(py),f(s),f(r),f(o),sup,f(vx),f(vy),0,0,c],
  m_observe:(...v)=>pack.m_observe_cause(...v.slice(0,-1),0,v.at(-1)),
  m_set_visible:(n,v)=>[6,f(n),0,v],m_set_still:v=>[8,0,0,v],
  m_height:(n,h,t)=>[3,f(n),f(t),0,f(h)],m_unheight:n=>[4,f(n)],m_remove:n=>[5,f(n)],
  m_begin:(n,p,x,y,t)=>[10,f(n),f(t),p,f(x),f(y)],
  m_pair_begin:(n,x,y,s,t)=>[11,f(n),f(t),0,f(x),f(y),f(s)],
  m_pair_update:(n,x,y,s,t)=>[12,f(n),f(t),0,f(x),f(y),f(s)],
  m_update:(n,x,y,t)=>[13,f(n),f(t),0,f(x),f(y)],
  m_end:(n,x,y,m,t)=>[16,f(n),f(t),m,f(x),f(y)],
  m_measured:(n,t)=>[15,f(n),f(t)],m_track:(n,x,y,t)=>[14,f(n),f(t),0,f(x),f(y)],
  m_held:n=>[17,f(n)],m_lower:t=>[18,0,f(t)],m_settle:()=>[19],m_gesture:i=>[44,i],
  m_pan_sample:(v,a,x,y,t)=>[20,v,f(t),a,f(x),f(y)],m_pan_release:(v,t)=>[21,v,f(t)],
  m_in_f64:(...xs)=>[41,xs.length],m_gp_events:()=>[43],m_gp_events_out:()=>[46],
  m_gp_register_dsl:(n,l)=>[31,f(n),l],
  m_gp_register_swipe:(n,d,k,r,h,t)=>[30,f(n),0,2,d,f(r),f(k),h,f(t)],
  m_gp_register_detents:(n,p,l,r)=>[30,f(n),0,1,p,f(r),l],
  m_gp_register_photo_transform:(n,x,y,l,h)=>[30,f(n),0,3,f(x),f(y),f(l),f(h)],
  m_gp_register_photo_drag:n=>[30,f(n),0,4],m_gp_cancel_pointer:id=>[38,id],
  m_gp_remove:id=>[36,id],m_gp_touch_action:n=>[32,f(n)],
  m_gp_pointer:(id,p,x,y,t,l,r,n)=>[33,id,f(t),p,f(x),f(y),f(l),f(r),n],
  m_gp_advance:t=>[34,0,f(t)],m_gp_next_deadline:()=>[35],m_gp_cancel_node:n=>[37,f(n)]
}
const floats=[10,11,17,19,35,42,44]
export function record(name,args,answer){
  const words=pack[name](...args)
  const op=words[0]
  const text=op===40 ? Buffer.from(args[0]).toString('hex') : ''
  const extra=op===41 && answer ? args.map(f) : []
  const output=Array.isArray(answer) ? answer : []
  let ret=floats.includes(op)?f(answer):answer
  if(op===40)ret=1
  if(Array.isArray(answer))ret=answer.length
  if(ret===undefined)ret=-1
  return [text,[...words,...Array(17-words.length).fill(0),...extra].map(x=>BigInt(x).toString(16)),BigInt(ret).toString(16),output]
}
