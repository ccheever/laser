// Run each entry with fresh SDK objects, first through the Rust reference,
// then through the production overlay and the challenged overlay.
pub fn on_presented() -> bool {
    let flag = Arc::new(AtomicBool::default());
    ffi::on_presented(&ProtocolObject(4u64), &ProtocolObject(true), flag.clone());
    flag.load(Ordering::Acquire)
}

pub fn record_presented() -> bool {
    LOG.set(None);
    ffi::record_presented(&ProtocolObject(true), record);
    LOG.get() == Some(true)
}

pub fn presented_handler() -> bool {
    LOG.set(None);
    let handler = ffi::presented_handler(record);
    let drawable = &ProtocolObject(true) as &Drawable;
    handler(NonNull::from(drawable));
    LOG.get() == Some(true)
}

pub fn presenting_completion() -> bool {
    let flag = Arc::new(AtomicBool::default());
    let cmd = &ProtocolObject(4u64) as &Cmd;
    ffi::presenting_completion(flag.clone())(NonNull::from(cmd));
    flag.load(Ordering::Acquire)
}

pub fn on_completed() -> bool {
    LOG.set(None);
    ffi::on_completed(&ProtocolObject(4u64), |ok| LOG.set(Some(ok)));
    LOG.get().unwrap()
}

pub fn on_main() -> bool {
    MAIN.set(true);
    LOG.set(None);
    POST.set(false);
    ffi::on_main(|_| LOG.set(Some(true)));
    LOG.get().unwrap() && !POST.get()
}

pub fn session_state() -> bool {
    SESSION.set((false, true, 0));
    READ.set(false);
    let session = ffi::session_state().unwrap();
    assert!(!READ.get() && !session.present && !session.on_console);
    session.asleep
}
