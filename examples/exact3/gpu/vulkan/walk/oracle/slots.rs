
#[test]
fn walk_limit_slots() {
    let cx = Rc::new(ffi::Context { fail: 0, trace: Default::default() });
    let slots = (0..3).map(|raw| Slot {
        last: u64::MAX, acquired: true, fence: Fence { raw }, semaphore: (),
    }).collect();
    let mut chain = Swapchain { pending: None, slots, chain: cx.clone() };
    let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        chain.acquire(&cx, u64::MAX - 1)
    })).unwrap_err();
    let message = error.downcast_ref::<String>().map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied());
    assert_eq!(message, Some("fewer than three frames outstanding"));
    assert!(chain.pending.is_none());
    assert!(chain.slots.iter().all(|s| s.last == u64::MAX && s.acquired));
    assert!(cx.trace.borrow().is_empty());
    chain.pending = Some((2, u32::MAX));
    assert_eq!(chain.acquire(&cx, 0), Ok((2, u32::MAX, false)));
    assert!(cx.trace.borrow().is_empty());
    chain.pending = None;
    assert_eq!(chain.acquire(&cx, u64::MAX), Ok((0, 2, true)));
    assert_eq!(*cx.trace.borrow(), [(1, 0), (2, 0), (3, 0)]);
}
