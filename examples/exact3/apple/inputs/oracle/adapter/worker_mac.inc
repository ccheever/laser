// @needs_wake
crate::k::ai_key(&mut self.words, false, request).unwrap()
// @finish
crate::k::ai_key(&mut self.words, true, request).unwrap()
// @resume
*self = [Self::Ready, Self::Whole, Self::Waiting].into_iter().nth(crate::k::ai_recovery(0,0,0).unwrap() as usize).unwrap();
// @refused
let tag = match self { Self::Ready=>0, Self::Whole=>1, Self::Waiting=>2 };
*self = [Self::Ready, Self::Whole, Self::Waiting].into_iter().nth(crate::k::ai_recovery(tag,2,verdict as u32).unwrap() as usize).unwrap();
// @project_identifiers
let held=visible.and_then(|frame|frame.rows.as_ref());
let empty=IdentifierRows::default();
let old=held.map_or(&empty,Arc::as_ref);
let mut fresh=IdentifierRows::default();
self.stamp=engine.test_identifiers(None, |slot,id,name| {
    fresh.text.push_str(name);
    fresh.entries.push((slot,id,fresh.text.len()));
});
let packet=|r:&IdentifierRows|r.entries.iter().flat_map(|&(s,id,end)|[s,id,u32::try_from(end).unwrap()]).collect::<Vec<_>>();
let matched=crate::k::ai_prefix(&packet(old),&packet(&fresh),old.text.as_bytes(),fresh.text.as_bytes()).unwrap();
let previous=visible.and_then(|frame|frame.stamp);
let same=self.stamp.map(|s|s.0)==previous.map(|s|s.0);
self.rows=match crate::k::ai_projection(u32::try_from(fresh.entries.len()).unwrap(),u32::try_from(old.entries.len()).unwrap(),matched,same).unwrap(){
    0=>None,
    1=>Some(Arc::new(fresh)),
    2=>Some(Arc::new(old.prefix(usize::try_from(matched).unwrap()))),
    3=>{self.stamp=previous;held.cloned()}
    4=>held.cloned(),
    _=>unreachable!()
};
// @lookup
let doc=self.documents.get(&target.node)?;
crate::k::ai_reader(session,self.session,target.revision,doc.since,self.revision,
                    target.generation,doc.generation).unwrap().then_some(doc)
// @exact_worker_draft_ready
let s=&*raw.cast::<WorkerSession>();
let err=!s.error.is_empty();
let replies=!s.pending_replies.is_empty();
let settled=s.worker.as_ref().is_some_and(|w|w.is_settled());
if !crate::k::ai_ready(err,replies,settled,true,false,false,false,false,false).unwrap(){return false}
let meta=s.meta.0.lock().unwrap();
#[allow(unused_mut)]
let (mut modules,mut calls,mut updates)=(true,false,false);
#[cfg(exact_mac_modules)]
{modules=meta.appkit.modules.settled()}
#[cfg(exact_mac_calls)]
{calls=!meta.appkit.calls.is_empty()}
#[cfg(exact_native)]
{updates=!meta.appkit.updates.is_empty()}
crate::k::ai_ready(err,replies,settled,modules,calls,updates,meta.closed,meta.error.is_some(),
                   meta.appkit.pending.is_some()).unwrap()
// @exact_worker_text_scale
let session=&mut *raw.cast::<WorkerSession>();
let Some(worker)=&session.worker else {return 0};
let result=worker.set_text_scale(scale);
let status=crate::k::ai_window(result.is_ok(),matches!(result,Err(Verdict::QueueFull)),false).unwrap();
if status==0 {session.error=format!("text scale refused ({:?})",result.unwrap_err())}
status
// @exact_worker_window_page
let session=&mut *raw.cast::<WorkerSession>();
let Some(worker)=&session.worker else {return 0};
let result=worker.set_window_page(focused,kept,restores);
let status=crate::k::ai_window(result.is_ok(),matches!(result,Err(Verdict::QueueFull)),false).unwrap();
if status==0 {session.error=format!("window page refused ({:?})",result.unwrap_err())}
status
// @exact_worker_resize_with_insets
let session=&mut *raw.cast::<WorkerSession>();
let Some(worker)=&session.worker else {return -1};
let result=worker.resize_with_insets(Viewport{width,height,font},insets);
let status=crate::k::ai_window(result.is_ok(),matches!(result,Err(Verdict::QueueFull)),true).unwrap();
match status {
    1=>session.viewport_height=crate::k::ai_height(f64::from(height)).unwrap(),
    -1=>session.error=format!("viewport update refused ({:?})",result.unwrap_err()),
    -2=>{},
    _=>unreachable!(),
}
status
// @exact_worker_field_settled
let s=&*raw.cast::<WorkerSession>();
let edit=s.edits.row(node);
crate::k::ai_field_settled(edit.is_some(),edit.map_or(0,|v|u32::try_from(v.generation).unwrap()),generation).unwrap()
// @exact_worker_identifiers
let s=&*raw.cast::<WorkerSession>();
let frame=s.meta.0.lock().unwrap().appkit.visible.clone();
if crate::k::ai_identifiers(frame.is_some(),false,false).unwrap()==0 {return cursor}
let names=frame.unwrap();
identifiers::read_test_identifiers(|since,visit|{
    match crate::k::ai_identifiers(true,since==names.stamp,names.rows.is_some()).unwrap(){
        1=>return None,
        2=>{
            let rows=names.rows.as_ref().unwrap();
            let mut slot=0;
            loop {
                slot=crate::k::ai_next(slot,rows.entries.len() as u64).unwrap();
                if slot==0 {break}
                let (key,id,text)=rows.get(usize::try_from(slot).unwrap()-1).unwrap();
                visit(key,id,text);
            }
        }
        3=>{},
        _=>unreachable!()
    }
    names.stamp
},cursor,ctx,receive)
