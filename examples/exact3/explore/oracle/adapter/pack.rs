use exact_model::*;
pub fn answer(a: Answer)->(u64,u64){match a{ Answer::Value(v)=>(0,v as u64), Answer::Failed(v)=>(1,v as u64)}}
pub fn pack(c:&Command)->[u64;6]{
 use Command::*;
 match c{
 Call{call,owner,action}=>[0,*owner,match call{exact_model::Call::Posted=>0,exact_model::Call::Sync(s)=>*s as u64+1},*action as u64,0,0],
 Drain=>[1,0,0,0,0,0],
 Deliver{ticket,completion}=>{let(k,v)=answer(completion.answer);[2,*ticket,completion.sequence,k,v,0]},
 ForeignDelivery{session,ticket,completion}=>{let(k,v)=answer(completion.answer);[3,*session,*ticket,completion.sequence,k,v]},
 Delay=>[4,0,0,0,0,0],Drop(t)=>[5,*t,0,0,0,0],Retire(o)=>[6,*o,0,0,0,0],
 Life{owner,life}=>[7,*owner,*life as _,0,0,0],
 Create{parent,kind,key}=>[8,*parent,*kind as _,*key,0,0],
 Suspend=>[9,0,0,0,0,0],Resume=>[10,0,0,0,0,0],Reload=>[11,0,0,0,0,0],RefuseNext=>[12,0,0,0,0,0],
 End=>[13,0,0,0,0,0],Restore=>[14,0,0,0,0,0],RestoreFrom(_)=>[15,0,0,0,0,0]}
}
pub fn kind(k:Kind)->u64{match k{Kind::OneShot=>0,Kind::Subscription=>1,Kind::Durable(r)=>2+r as u64}}
pub fn observation(o:&Observation)->Vec<u64>{
 let mut v=vec![o.session,o.generation,o.ended as _,o.suspended as _,o.revision,o.refuse_next as _,14,0,0,0,0,0,0,0];
 v.push(o.owners.len() as _);
 for t in &o.owners{v.extend([t.id,t.parent.is_some() as _,t.parent.unwrap_or_default(),t.kind as _,t.key,t.life as _])}
 v[7]=v.len() as _;
 v.push(o.capabilities.len() as _);
 for t in &o.capabilities{
 let i=&t.work.identity;
 v.extend([i.ticket,i.session,i.generation,i.owner,kind(i.kind)]);
 v.extend([0;12]);
 }
 v
}
