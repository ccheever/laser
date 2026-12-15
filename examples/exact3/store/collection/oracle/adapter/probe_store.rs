use col_boundary as k;
impl<S> Metered<'_,S>{
    fn recording(&self,event:u32,success:bool)->u32{
        let mut state=self.trace.get();
        let code=k::col_probe_meter(&mut state,event,success).unwrap();
        self.trace.set(state);
        code
    }
}
pub(super) fn traffic(t:FileIo)->[u64;10]{
    [t.write_bytes,t.sync_calls,t.directory_syncs,t.read_calls,t.read_bytes,t.write_calls,t.idle_log_bytes,t.fill_log_bytes,t.renames,t.maintenance_slices]
}
pub(super) fn sum(total:&mut FileIo,item:FileIo,commit:bool,offer:bool){
    let mut v=traffic(*total);
    assert!(k::col_probe_io(&mut v,&traffic(item),commit,offer).unwrap());
    [total.write_bytes,total.sync_calls,total.directory_syncs,total.read_calls,total.read_bytes,total.write_calls,total.idle_log_bytes,total.fill_log_bytes,total.renames,total.maintenance_slices]=v;
}
// body totals
let(mut offer,mut all)=(self.prepare_io,self.prepare_io);
for event in &self.events{
    let commit=matches!(event.operation,Operation::Commit{..});
    sum(&mut all,event.io(),commit,false);
    sum(&mut offer,event.io(),commit,true);
}
(offer,all)
// body measure
assert_ne!(self.recording(0,false),0,"take the previous commit before measuring");
// body take_commit
(self.recording(3,false)==2).then(||self.commit.take().unwrap())
// body take_maintenance
(self.recording(5,false)==2).then(||self.maintenance.take().unwrap())
// body drop
let result=(self.close)(self.inner.take().unwrap());
if !k::col_probe_close(std::thread::panicking(),result.is_ok()).unwrap(){result.expect("store did not close cleanly")}
// body work
let mut h=[0;7];
assert!(k::col_probe_begin(&mut h,trace.is_some()).unwrap());
for (key,value) in batch.entries(){
    assert!(k::col_probe_entry(&mut h,key.len() as u64,value.map_or(0,|v|v.len()as u64)).unwrap());
}
let size=(h[1]as usize,h[2]as usize);
let maintain=|inner:&mut S,commit:Option<&mut Commit>|{
    if let Some(commit)=commit{
        let(result,event)=maintenance(inner,meter,observe);
        commit.events.push(event);
        result
    }else{inner.maintain()}
};
let mut result=Ok(());
loop{
    let status=match result{Ok(())=>0,Err(Refusal::Busy)=>1,Err(_)=>2};
    result=match k::col_probe_offer(&mut h,status).unwrap(){
        1=>serve(inner,size,&mut |inner|maintain(inner,trace.as_deref_mut())),
        2=>{
            let mut phase=0;
            let mut start=None;
            let mut end=None;
            let mut reply=None;
            loop {
                phase=k::col_probe_timed(trace.is_some(),phase).unwrap();
                match phase {
                    1=>start=Some(Instant::now()),
                    2=>reply=Some(inner.commit(batch,mode)),
                    3=>end=Some(Instant::now()),
                    4=>trace.as_mut().unwrap().events.push(Timed{start:start.unwrap(),end:end.unwrap(),
                        operation:Operation::Commit{io:meter(inner),busy:matches!(reply,Some(Err(Refusal::Busy)))}}),
                    0=>break reply.unwrap(),
                    _=>unreachable!(),
                }
            }
        },
        3=>pending(inner,size,&mut |inner|maintain(inner,trace.as_deref_mut())).map(drop),
        4=>return result,
        _=>unreachable!()
    }
}
// body commit
let action=self.recording(1,false);
assert_ne!(action,0,"collection offered two store commits");
let mut trace=(action==3).then(||Commit{given:Given::count(batch),prepare_io:self.take_io(),events:Vec::new()});
let result=work(self.inner.as_mut().unwrap(),batch,mode,(self.serve,self.pending),self.meter,self.observe,trace.as_mut());
self.recording(2,result.is_ok());
if self.trace.get()[1]!=0{self.commit.set(trace)}
result
// body maintain
let(result,timed)=maintenance(self.inner.as_mut().unwrap(),self.meter,self.observe);
self.recording(4,result.is_ok());
self.maintenance.set(Some(timed));
result
// body native_pending
let mut step=0;
let mut reply=false;
loop{
    step=k::col_probe_pending(step,reply).unwrap();
    reply=match step{
        1=>maintain(store)?,
        2=>store.commit_held(bytes,entries),
        3=>return Ok(false),
        4=>return Ok(true),
        _=>unreachable!()
    };
}
// body native_serve
let mut step=0;
let mut reply=false;
loop{
    step=k::col_probe_serve(step,bytes as u64,entries as u64,reply).unwrap();
    reply=match step{
        1=>store.jump(false),
        2|6=>store.commit_held(0,0),
        3=>maintain(store)?,
        4=>return Err(Refusal::Busy),
        5=>return Ok(()),
        _=>unreachable!()
    }
}
// body native
let mut args=[0;2];
let mut phase=k::col_probe_resource(false,0,true,&mut args).unwrap();
let directory=NativeDirectory::new(args[0].try_into().unwrap(),Default::default());
let mut handle=None;
let mut failure=None;
loop {
    match phase {
        2=>match directory.create(path,args[0].try_into().unwrap(),args[1].try_into().unwrap()){
            Ok(h)=>handle=Some(h),Err(e)=>failure=Some(e)
        }
        4=>failure=directory.close(handle.take().unwrap()).err(),
        6=>return run(&Native{path,directory:&directory,close:&|h|directory.close(h)}),
        7=>Result::<(),_>::Err(failure.take().unwrap()).unwrap(),
        _=>unreachable!()
    }
    phase=k::col_probe_resource(false,phase,failure.is_none(),&mut args).unwrap();
}
// body sqlite
let mut args=[0;2];
let phase=k::col_probe_resource(true,0,true,&mut args).unwrap();
assert_eq!(phase,1);
vfs::exclusive(|| {
    let vfs=vfs::Meter::new();
    let mut handle=None;
    let mut failure=None;
    let mut phase=phase;
    loop {
        phase=k::col_probe_resource(true,phase,failure.is_none(),&mut args).unwrap();
        match phase {
            3=>match SqliteDirectory::open_exclusive(path,args[0].try_into().unwrap()){
                Ok(h)=>handle=Some(h),Err(e)=>failure=Some(e)
            }
            4=>failure=SqliteDirectory.close(handle.take().unwrap()).err(),
            5=>{vfs.take();}
            6=>return run(&Sqlite{
                path,close:&|store|{let result=SqliteDirectory.close(store);vfs.take();result},
                meter:&|_|vfs.take(),activity:&|_|Activity::Sqlite(vfs.checkpoints()),
            }),
            7=>Result::<(),_>::Err(failure.take().unwrap()).unwrap(),
            _=>unreachable!()
        }
    }
})
