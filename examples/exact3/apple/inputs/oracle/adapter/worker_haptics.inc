// @publish_haptics
let mut cues = Vec::new();
self.loaded.engine.take_haptics(|cue| cues.push(cue));
if crate::k::ai_queue_size(false,0,u32::try_from(cues.len()).unwrap()).unwrap()==0 {return false}
let mut m = self.meta.0.lock().unwrap();
let closed = m.closed;
let count = u32::try_from(m.haptics.len()).unwrap();
let extra = u32::try_from(cues.len()).unwrap();
let capacity = crate::k::ai_queue_size(closed, count, extra).unwrap();
m.haptics.resize(capacity as usize, 0);
match crate::k::ai_haptics(&mut m.haptics, count, &cues, closed).unwrap() {
    0 | 1 => false,
    2 => true,
    _ => unreachable!(),
}
// @exact_worker_take_haptics
if crate::k::ai_take(!raw.is_null(), emit.is_some(), 1).unwrap() == 0 {return}
let session = &*raw.cast::<WorkerSession>();
let cues = std::mem::take(&mut session.meta.0.lock().unwrap().haptics);
let mut i = 0;
loop {
    let code = crate::k::ai_emit(&cues, i).unwrap();
    if code < 0 {return}
    emit.unwrap()(context, code as u8);
    i += 1;
}
