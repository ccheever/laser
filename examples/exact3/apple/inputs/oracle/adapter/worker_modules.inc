// @gesture
let Event::Shown{input,..}=event else {return false};
#[cfg(exact_native)]
let submit=matches!(**input,Event::Submit{..});
#[cfg(not(exact_native))]
let submit=false;
crate::k::ai_gesture(true,matches!(**input,Event::Press{..}),cfg!(exact_native),submit).unwrap()
// @posted
self.activated=crate::k::ai_activation(gesture,verdict as u32,Verdict::Accepted as u32).unwrap();
// @committed
self.activated=crate::k::ai_activation(self.activated,Verdict::Queued as u32,verdict as u32).unwrap();
// @settled
crate::k::ai_settled(&self.state,&self.live).unwrap()
// @push
let (id,stamp,stream)=match &notice{
    Notice::Start{id,stamp,stream,..}=>(*id,Some(stamp.clone()),*stream),
    Notice::Cancel(id)=>(*id,None,false),
};
let n=self.notices.len();
let slot=self.stamps.len();
let live_words=self.state[0].checked_add(1).and_then(|v|v.checked_mul(3)).unwrap();
let notice_words=u32::try_from(n).unwrap().checked_add(1).and_then(|v|v.checked_mul(3)).unwrap();
self.live.resize(usize::try_from(live_words).unwrap(),0);
self.tracking.resize(usize::try_from(notice_words).unwrap(),0);
let pos=crate::k::ai_modules(&mut self.state,&mut self.live,&mut self.tracking,id,
                             slot as u64,n as u64,stamp.is_some(),stream).unwrap();
let index=usize::try_from(pos).unwrap();
self.stamps.push(stamp);
self.live.truncate(usize::try_from(self.state[0]).unwrap()*3);
let mut previous=std::mem::take(&mut self.stamps);
for row in self.live.chunks_exact_mut(3){
    let value=previous[usize::try_from(row[1]).unwrap()].take().unwrap();
    row[1]=self.stamps.len() as u64;
    self.stamps.push(Some(value));
}
if index==n { self.notices.push(notice) } else { self.notices.remove(index); }
// @exact_worker_app_modules_take
let session=&*raw.cast::<WorkerSession>();
let notices={
    let mut meta=session.meta.0.lock().unwrap();
    let p=&mut meta.appkit.modules;
    assert!(crate::k::ai_module_take(&mut p.state,u32::try_from(p.notices.len()).unwrap()).unwrap());
    std::mem::take(&mut p.notices)
};
for notice in notices {notice.send(owner,receive,cancel)}
// @exact_worker_app_modules_live
let session=&*raw.cast::<WorkerSession>();
let meta=session.meta.0.lock().unwrap();
let p=&meta.appkit.modules;
crate::k::ai_module_live(&p.state,&p.live,id).unwrap()
// @publish_modules
let pending=&mut self.modules.pending;
#[cfg(exact_mac_calls)]
pending.append(&mut self.meta.0.lock().unwrap().appkit.modules.inbox);
let notices=pending.collect(&mut self.loaded.engine,std::mem::take(&mut self.modules.activated));
let calls=pending.take_ordinary();
if !crate::k::ai_module_publication(notices.len() as u64,calls.len() as u64).unwrap() {return false}
let mut meta=self.meta.0.lock().unwrap();
#[cfg(exact_mac_calls)]
meta.appkit.calls.extend(calls);
for notice in notices {meta.appkit.modules.push(notice)}
true
// @deliver_module
let (finish,id)=match answer {Answer::Finish(i)=>(true,i),Answer::Sample(i)=>(false,i)};
let value=match reply {Reply::Called(v)=>Some(v),_=>None};
let engine=&mut self.loaded.engine;
let pending=&mut self.modules.pending;
let verdict=match crate::k::ai_module_delivery(value.is_some(),finish,matches!(&value,Some(Ok(_)))).unwrap(){
    0=>return Verdict::Dropped,
    1=>Verdict::Dropped,
    2=>pending.publish(engine,id,&value.unwrap().unwrap()),
    3=>pending.complete(engine,id,true,&value.unwrap().unwrap()),
    4=>pending.complete(engine,id,false,&[]),
    _=>unreachable!()
};
self.loaded.settle(self.loaded.now());
self.loaded.forget_turns(self.loaded.next_turn_index());
self.refresh_meta();
verdict
