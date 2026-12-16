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
    Notice::Start{id,stamp,stream,..}=>(*id,Some(encode_stamp(stamp)),*stream),
    Notice::Cancel(id)=>(*id,None,false),
};
let n=self.notices.len();
self.stamps.push(Default::default());
let live_words=self.state[0].checked_add(1).and_then(|v|v.checked_mul(3)).unwrap();
let notice_words=u32::try_from(n).unwrap().checked_add(1).and_then(|v|v.checked_mul(3)).unwrap();
self.live.resize(usize::try_from(live_words).unwrap(),0);
self.tracking.resize(usize::try_from(notice_words).unwrap(),0);
let pos=crate::k::ai_start_module(&mut self.state,&mut self.live,&mut self.tracking,
            &mut self.stamps,id,&stamp.unwrap_or_default(),stamp.is_some(),stream).unwrap();
let index=usize::try_from(pos).unwrap();
self.stamps.truncate(usize::try_from(self.state[0]).unwrap());
self.live.truncate(self.stamps.len()*3);
if index==n { self.notices.push(notice) } else { self.notices.remove(index); }
// @exact_worker_app_modules_take
let session=&*raw.cast::<WorkerSession>();
let notices={
    let mut meta=session.meta.0.lock().unwrap();
    let p=&mut meta.appkit.modules;
    assert!(crate::k::ai_module_take(&mut p.state,u32::try_from(p.notices.len()).unwrap()).unwrap());
    std::mem::take(&mut p.notices)
};
let count=notices.len() as u64;
let mut held=notices.into_iter();
let mut cursor=0;
loop {
    cursor=crate::k::ai_next(cursor,count).unwrap();
    if cursor==0 {break}
    held.next().unwrap().send(owner,receive,cancel)
}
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
