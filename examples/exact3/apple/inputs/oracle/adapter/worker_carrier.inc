// @receive_requests
self.work_queue.extend(work);
let queued: Vec<_> = self.work_queue.iter().map(|w| w.capability.ticket).collect();
let replies: Vec<_> = self.pending_replies.iter().map(|p| p.0.ticket).collect();
let separate = self.pending_replies.iter().map(|(_c, _)| {
    #[allow(unused_mut)]
    let mut private = false;
    #[cfg(exact_mac_modules)]
    { private |= _c.module.is_some(); }
    #[cfg(exact_mac_calls)]
    { private |= _c.app_call.is_some(); }
    private as u8
}).collect::<Vec<_>>();
let mut keep = vec![0; queued.len() + replies.len() + cancelled.len()];
let mut slots=vec![0;2+queued.len()+replies.len()];
let n=self.cancelled_queue.len();
self.cancelled_queue.resize(n+cancelled.len(),0);
let used=crate::k::ai_route(&queued,&replies,&separate,&cancelled,&mut keep,&mut slots,
                           &mut self.cancelled_queue,u32::try_from(n).unwrap()).unwrap();
self.cancelled_queue.truncate(usize::try_from(used).unwrap());
fn transfer<T>(queue:&mut VecDeque<T>,slots:&[u32]) {
    let mut handles:Vec<_>=queue.drain(..).map(Some).collect();
    for &slot in slots {queue.push_back(handles[usize::try_from(slot).unwrap()].take().unwrap())}
}
let mid=2+usize::try_from(slots[0]).unwrap();
transfer(&mut self.work_queue,&slots[2..mid]);
transfer(&mut self.pending_replies,&slots[mid..mid+usize::try_from(slots[1]).unwrap()]);
// @retry_replies
if crate::k::ai_retry(!self.pending_replies.is_empty(),self.worker.is_some()).unwrap() {
    if let Err(error) = self.worker.as_ref().unwrap().deliver_pending(&mut self.pending_replies) {
        self.error = crate::session_k::diagnostic(8,error);
    }
}
// @exact_worker_carrier_poll
let s = &mut *raw.cast::<WorkerSession>();
if let Some(ref worker) = s.worker {
    let (work, cancelled) = worker.take_requests();
    s.receive_requests(work, cancelled);
}
loop {
    let mut ticket=[0];
    let has=crate::k::ai_abort_next(&s.cancelled_queue,&mut s.abort_cursor,&mut ticket).unwrap();
    match crate::k::ai_poll(u64::from(has),s.work_queue.len() as u64).unwrap() {
        0 => {s.cancelled_queue.clear();s.abort_cursor=[0];return},
        1 => abort(context,ticket[0]),
        2 => start(context, Box::into_raw(Box::new(s.work_queue.pop_front().unwrap())).cast()),
        _ => unreachable!(),
    }
}
// @parse_fixture_rows
use exact_loader::faults::{Action, Row};
let size = u32::try_from(text.len()).map_err(|_|"fixture too large")?;
let mut rows = vec![0u32; usize::try_from(size.saturating_add(6)).unwrap()];
let mut bytes = vec![0; text.len()];
let count = crate::json_k::ai_fixture(text.as_bytes(), &mut rows, &mut bytes).unwrap();
match count {
    -1 => return Err("fixture too large".into()),
    -3 => return Err("fixture needs prefix".into()),
    -4 => return Err("fixture needs method".into()),
    -5 => return Err("fixture needs body".into()),
    x if x < 0 => return Err("invalid fixture JSON".into()),
    _ => {}
}
let field = |p: &[u32]| {
    let start = usize::try_from(p[0]).unwrap();
    bytes[start..start+usize::try_from(p[1]).unwrap()].to_vec()
};
Ok(rows[..usize::try_from(count).unwrap()*6].chunks_exact(6).map(|r| Row {
    prefix: String::from_utf8(field(r)).unwrap(),
    method: Some(String::from_utf8(field(&r[2..])).unwrap()),
    action: Action::Answer(Reply::Response {
        status: 200, headers: vec![], body: field(&r[4..]),
    }),
    after: 0, park: false, times: None,
}).collect())
// @exact_worker_carrier_request_debug
use exact_engine_api::{Kind,Recovery};
let w = &*raw.cast::<Work<WorkerCapability>>();
let info = &w.capability.info;
let tag = match info.kind {
    Kind::OneShot => 0,
    Kind::Subscription => 1,
    Kind::Durable(Recovery::Idempotent) => 2,
    Kind::Durable(Recovery::Unknown) => 3,
};
let mut bytes = Vec::new();
let mut ends = Vec::new();
for s in [&w.method, &w.target, &w.url].into_iter().chain(w.headers.iter().flat_map(|(k,v)| [k,v])) {
    bytes.extend_from_slice(s.as_bytes());
    ends.push(u32::try_from(bytes.len()).unwrap());
}
let mut result = vec![0; 256];
loop {
    let size = crate::json_k::ai_debug(info.ticket, info.session, info.generation, info.owner,
                                      tag, w.forced, &bytes, &ends, &w.body, &mut result).unwrap();
    if size == -1 {
        let capacity=u32::try_from(result.len()).unwrap();
        assert_ne!(capacity,u32::MAX,"debug output too large");
        result.resize(usize::try_from(capacity.saturating_mul(2)).unwrap(), 0);
        continue;
    }
    result.truncate(usize::try_from(size).unwrap());
    *len = result.len();
    return Box::into_raw(result.into_boxed_slice()).cast();
}
// @exact_worker_wake
let s=&mut *raw.cast::<WorkerSession>();
if !ran.is_null(){*ran=false;}
let queued=match arm.as_ref() {
    Some(a)=>{
        let engine_now=s.clock.lock().unwrap().to_engine_ms(now);
        s.queue_signal(WorkerSignal::Deadline(*a,engine_now)).is_ok()
    }
    None=>false,
};
let answer=crate::k::ai_wake_reply(!arm.is_null(),queued).unwrap();
if !ran.is_null(){*ran=answer&2!=0;}
answer&1!=0
// @exact_worker_carrier_open_kept
let s=&mut *raw.cast::<WorkerSession>();
if crate::k::ai_kept(!kept.is_null(), kept_len as u64).unwrap() {
    *s.pending_kept_seed.lock().unwrap()=Some(slice::from_raw_parts(kept,kept_len).to_vec());
}
exact_worker_open(raw,url,url_len)
// @exact_worker_carrier_deliver
let s=&mut *raw.cast::<WorkerSession>();
let reply=*Box::from_raw(reply.cast::<Reply>());
let req=&*request.cast::<Work<WorkerCapability>>();
s.output=match crate::k::ai_delivery(s.worker.is_some(),false,false).unwrap() {
    0=>"Ended".into(),
    1=>{
        s.pending_replies.push_back((req.capability.clone(),reply));
        let result=s.worker.as_ref().unwrap().deliver_pending(&mut s.pending_replies);
        match crate::k::ai_delivery(true,true,result.is_ok()).unwrap() {
            2=>"Accepted".into(),
            3=>{s.pending_replies.pop_back();crate::session_k::diagnostic(0,result.unwrap_err())}
            _=>unreachable!()
        }
    }
    _=>unreachable!(),
};
*len=s.output.len();
s.output.as_ptr()
// @exact_worker_deadline
let s=&*raw.cast::<WorkerSession>();
let m=s.meta.0.lock().unwrap();
let op=crate::k::ai_issue(m.armed_deadline.is_some(),!when.is_null(),!leeway.is_null(),!out_arm.is_null()).unwrap();
if op==0 {return false}
let arm=m.armed_deadline.unwrap();
let clock=s.clock.lock().unwrap();
let (at,tol)=crate::entries::arm(Some(arm.time),clock.to_engine_ms(now)).unwrap();
let host_at=clock.to_host_ms(at);
drop(clock);
if op&1!=0 {*when=host_at}
if op&2!=0 {*leeway=tol}
if op&4!=0 {*out_arm=Box::into_raw(Box::new(arm))}
true
