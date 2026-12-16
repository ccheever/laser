// Appended to the untouched reference ffi module only.
#[cfg(test)]
pub(crate) fn aw_reference_wake(bits: u64) {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    static SLOT: AtomicUsize = AtomicUsize::new(0);
    static ARG: AtomicUsize = AtomicUsize::new(0);
    extern "C" fn signal(ctx: usize) { SLOT.store(1,SeqCst); ARG.store(ctx,SeqCst); }
    extern "C" fn release(ctx: usize) { SLOT.store(2,SeqCst); ARG.store(ctx,SeqCst); }
    let notify=bits&1!=0;
    let free=bits&2!=0;
    let mut live=Some(WakeCallback{context:bits as usize,signal:if notify{Some(signal)}else{None},
        release:if free{Some(release)}else{None}});
    for closing in [false,true] {
        SLOT.store(0,SeqCst);
        ARG.store(0,SeqCst);
        if closing { drop(live.take()); } else { live.as_ref().unwrap().fire(); }
        let req=crate::k::aw_wake(bits,notify,free,closing).unwrap();
        assert_eq!((req.slot as usize,req.context as usize),(SLOT.load(SeqCst),ARG.load(SeqCst)),"wake {bits} {closing}");
    }
}
