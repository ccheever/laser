// @set_host
self.now_fn = Some(now);
self.host_origin = if crate::k::ai_needs_origin(self.last_ms).unwrap() {
    let host = unsafe { now() };
    let mut origin = [0];
    crate::k::ai_origin(host, self.boot.elapsed().as_secs_f64()*1000., &mut origin)
        .unwrap().then(|| f64::from_bits(origin[0]))
} else {
    None
};
// @post_input
if let Some(q)=queued.as_mut(){*q=false}
let visible=if identity.is_null() {self.shown()} else {None};
let shown=match crate::k::ai_input(!identity.is_null(),visible.is_some()).unwrap(){
    1=>*identity,
    2=>visible.unwrap(),
    0=>{
        self.error="missing shown identity; query shown_identity first".into();
        return false;
    }
    _=>unreachable!(),
};
self.queue_input(t,shown,input,queued)
// @take_waiting_ms
if let Some(rev)=self.drain_mailbox(){return Some(rev)}
let deadline=std::time::Instant::now()+std::time::Duration::from_millis(timeout_ms);
let mut seen=self.meta.0.lock().unwrap().publish_seq;
loop {
    if let Some(rev)=self.drain_mailbox(){return Some(rev)}
    let now=std::time::Instant::now();
    let expired=u64::from(now>=deadline);
    if crate::k::ai_wait(expired,1,seen,seen,false).unwrap()==0 {break}
    let m=self.meta.0.lock().unwrap();
    match crate::k::ai_wait(expired,1,seen,m.publish_seq,m.closed).unwrap(){
        0=>break,
        1=>{seen=m.publish_seq;continue}
        2=>{},
        _=>unreachable!(),
    }
    let (guard,res)=self.meta.1.wait_timeout(m,deadline-now).unwrap();
    seen=guard.publish_seq;
    drop(guard);
    if res.timed_out(){break}
}
self.drain_mailbox()
// @sample
let raw = match self.now_fn {
    Some(f) => unsafe { f() },
    None => self.boot.elapsed().as_secs_f64() * 1000.,
};
self.last_ms = crate::k::ai_sample(self.last_ms, raw, self.host_origin.unwrap_or_default(),
                                   self.host_origin.is_some()).unwrap();
self.last_ms
// @to_host_ms
crate::k::ai_translate(engine_ms, self.host_origin.unwrap_or_default(),
                       self.host_origin.is_some(), true).unwrap()
// @to_engine_ms
crate::k::ai_translate(host_ms, self.host_origin.unwrap_or_default(),
                       self.host_origin.is_some(), false).unwrap()
// @admit_signal
let before = pending.len();
pending.push_back(payload);
let result = post();
let keep = crate::k::ai_signal(before as u64, result.is_ok()).unwrap();
pending.truncate(usize::try_from(keep).unwrap());
result
// @record_scroll_nodes_from
let mut changes = Vec::new();
for rem in &rev.removals {
    if rem.table == exact_scene::Table::Node as u32 {
        // Rust takes the low word of a scene key, independent of the row count.
        changes.extend([u32::try_from(rem.key & 0xffff_ffff).unwrap(), 0]);
    }
}
for row in &rev.nodes {
    changes.extend([row.node, row.flags & exact_scene::flag::SCROLLS]);
}
let mut ids = live.iter().copied().collect::<Vec<_>>();
let old = u32::try_from(ids.len()).unwrap();
let extra=u32::try_from(changes.len()).unwrap()/2;
ids.resize(usize::try_from(old.checked_add(extra).unwrap()).unwrap(), 0);
let count = crate::k::ai_nodes(&mut ids, old, rev.header.whole != 0, &changes).unwrap();
ids.truncate(usize::try_from(count).unwrap());
*live = ids.into_iter().collect();
// @exact_worker_scrolled
let s = &mut *raw.cast::<WorkerSession>();
let Some(ref worker) = s.worker else { return false };
let appkit = cfg!(exact_host_appkit);
let request = crate::k::ai_scroll(offset, maximum, appkit, completed).unwrap();
if request == 0 {
    s.error = "invalid worker scroll offset or range".into();
    return false;
}
let t = *target;
let (record, value) = scroll_observation(session, publication_generation, t, offset, maximum, completed);
let event = Event::Observed { record, value };
let post = match request {
    1 => worker.post_scroll_coalesced(event),
    2 => worker.post_scroll_or_wake(event),
    _ => unreachable!(),
};
let v = post.err().unwrap_or(Verdict::Accepted);
let prev = s.last_scroll_offset.get(&t.node).copied();
match crate::k::ai_after_scroll(v as u32, appkit, completed, prev.is_some(),
                                prev.unwrap_or_default(), offset, s.viewport_height).unwrap() {
    -1 => { s.error = format!("worker scroll {v:?}"); false }
    0 => false,
    1 => true,
    code @ (2 | 3) => {
        s.last_scroll_offset.insert(t.node, offset);
        if code == 3 { s.wait_next_take_ms = 24; }
        true
    }
    _ => unreachable!(),
}
// @exact_worker_open
let s=&mut *raw.cast::<WorkerSession>();
let Some(ref worker)=s.worker else {return false};
let bytes=if url.is_null(){&[][..]} else {slice::from_raw_parts(url,len)};
let Some(path)=crate::session_k::location(bytes) else {return false};
worker.open(path).is_ok()
