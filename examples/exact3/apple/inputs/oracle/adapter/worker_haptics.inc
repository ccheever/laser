// @publish_haptics
let mut cues = Vec::new();
self.loaded.engine.take_haptics(|cue| cues.push(cue));
let extra = cues.len() as u64;
if crate::k::ai_batch(false,false,0,extra).unwrap()==0 {return false}
let mut m = self.meta.0.lock().unwrap();
let count = m.haptics.len();
let op = crate::k::ai_batch(true,m.closed,count as u64,extra).unwrap();
if op==0 {return false}
let total = crate::k::ai_queue_size(m.closed,count as u64,extra).unwrap();
m.haptics.resize(usize::try_from(total).unwrap(),0);
let mut dst = &mut m.haptics[count..];
let mut src = &cues[..];
loop {
    let len = usize::try_from(crate::k::ai_byte_loan(src.len() as u64).unwrap()).unwrap();
    if len==0 {return op==2}
    let (out,rest) = dst.split_at_mut(len);
    let (part,more) = src.split_at(len);
    assert_eq!(crate::k::ai_haptics(out,0,part,false).unwrap(),2);
    dst = rest;
    src = more;
}
// @exact_worker_take_haptics
if crate::k::ai_take(!raw.is_null(),emit.is_some(),1).unwrap()==0 {return}
let session = &*raw.cast::<WorkerSession>();
let cues = std::mem::take(&mut session.meta.0.lock().unwrap().haptics);
let mut slot = 0;
loop {
    slot = crate::k::ai_next(slot,cues.len() as u64).unwrap();
    if slot==0 {return}
    let code = crate::k::ai_emit(&cues[usize::try_from(slot).unwrap()-1..usize::try_from(slot).unwrap()],0).unwrap();
    emit.unwrap()(context,u8::try_from(code).unwrap());
}
