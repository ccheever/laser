fn hold_once<T>(
    stamp: &ad_bindings::AdFence,
    live: &AtomicU64,
    committed: &dyn Committed,
    then: impl FnOnce() -> T,
) -> Option<T> {
    let mut job = ad_bindings::ad_begin_hold(stamp).unwrap();
    let (mut then, mut out) = (Some(then), None);
    let held = committed.holding(job.stamp.revision, true, &mut || {
        match ad_bindings::ad_visit_hold(&mut job, live.load(SeqCst)).unwrap() {
            0 => (),
            1 => out = Some(then.take().unwrap()()),
            2 => out = None,
            _ => unreachable!(),
        }
    });
    match ad_bindings::ad_finish_hold(&job, held.is_ok()).unwrap() {
        true => out,
        false => None,
    }
}
