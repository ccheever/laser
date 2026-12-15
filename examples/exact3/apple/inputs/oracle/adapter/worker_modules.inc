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
self.live.resize((self.state[0] as usize+1)*3,0);
self.tracking.resize((n+1)*3,0);
let pos=crate::k::ai_modules(&mut self.state,&mut self.live,&mut self.tracking,id,
                             slot as u64,n as u64,stamp.is_some(),stream).unwrap();
let index=usize::try_from(pos).unwrap();
self.stamps.push(stamp);
self.live.truncate(self.state[0] as usize*3);
let mut previous=std::mem::take(&mut self.stamps);
for row in self.live.chunks_exact_mut(3){
    let value=previous[row[1] as usize].take().unwrap();
    row[1]=self.stamps.len() as u64;
    self.stamps.push(Some(value));
}
if index==n { self.notices.push(notice) } else { self.notices.remove(index); }
// @exact_worker_app_modules_take
let session=&*raw.cast::<WorkerSession>();
let notices={
    let mut meta=session.meta.0.lock().unwrap();
    let p=&mut meta.appkit.modules;
    assert!(crate::k::ai_module_take(&mut p.state,p.notices.len() as u32).unwrap());
    std::mem::take(&mut p.notices)
};
for notice in notices {notice.send(owner,receive,cancel)}
// @exact_worker_app_modules_live
let session=&*raw.cast::<WorkerSession>();
let meta=session.meta.0.lock().unwrap();
let p=&meta.appkit.modules;
crate::k::ai_module_live(&p.state,&p.live,id).unwrap()
