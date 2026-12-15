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
assert!(crate::k::ai_retire(&queued, &replies, &separate, &cancelled, &mut keep).unwrap());
let mut retained = keep.into_iter().map(|b| b != 0);
self.work_queue.retain(|_| retained.next().unwrap());
self.pending_replies.retain(|_| retained.next().unwrap());
self.cancelled_queue.extend(cancelled.into_iter().filter(|_| retained.next().unwrap()));
// @retry_replies
if crate::k::ai_retry(!self.pending_replies.is_empty(),self.worker.is_some()).unwrap() {
    if let Err(error) = self.worker.as_ref().unwrap().deliver_pending(&mut self.pending_replies) {
        self.error = format!("response delivery refused: {error:?}");
    }
}
// @exact_worker_carrier_poll
let s = &mut *raw.cast::<WorkerSession>();
if let Some(ref worker) = s.worker {
    let (work, cancelled) = worker.take_requests();
    s.receive_requests(work, cancelled);
}
loop {
    match crate::k::ai_poll(s.cancelled_queue.len() as u64,s.work_queue.len() as u64).unwrap() {
        0 => return,
        1 => abort(context, s.cancelled_queue.pop_front().unwrap()),
        2 => start(context, Box::into_raw(Box::new(s.work_queue.pop_front().unwrap())).cast()),
        _ => unreachable!(),
    }
}
