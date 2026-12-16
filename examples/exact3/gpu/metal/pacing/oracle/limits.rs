// Only the harness catches a panic. Read the poisoned slot through
// Shared::slot just like other callers and compare every affected field.
pub fn limits() {
    let checked = std::env::args().nth(1).unwrap() == "yes";
    std::panic::set_hook(Box::new(|_| {}));
    for (op, held, idle, delivered, paused, stale) in [
        (0, true, 2, 7, false, false),
        (1, true, 1, u64::MAX, false, false),
        (1, true, 3, u64::MAX, false, false),
        (1, false, u32::MAX, u64::MAX, false, false),
        (1, true, u32::MAX, 7, false, false),
        (1, true, u32::MAX, u64::MAX, false, false),
        (1, true, 1, u64::MAX, true, false),
        (1, true, 1, u64::MAX, false, true),
        (3, true, 2, 7, false, false),
        (4, true, 2, 7, true, false),
        (5, true, 2, 7, false, false),
    ] {
        let shared = Shared::default();
        {
            let mut s = shared.slot();
            s.pending = held.then(|| loan(3)).into();
            s.idle = idle;
            s.delivered = delivered;
            s.paused = paused;
            s.awaiting_resize = true;
            s.generation = u64::MAX;
            s.begun = u64::MAX;
        }
        let arg = u64::MAX - u64::from(stale);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
            0 => shared.begin_update(),
            1 => {
                let pause = shared.deliver(None, loan(0).update, arg);
                u64::from(pause) + 2 * u64::from(shared.slot().delivered != delivered)
            }
            3 => { shared.pause(); 5 }
            4 => { shared.resume(97); 5 }
            _ => { shared.retire(None).unwrap(); 5 }
        }));
        let s = shared.slot();
        let panic = result.is_err();
        let action = result.unwrap_or(0);
        let pending = s.pending.is_some();
        let serial = s.pending.as_ref().map_or(0, |p| p.update.serial);
        println!("gm_test_limit(op: {op}, arg: {arg}, held: {held}, idle: {idle}, delivered: {delivered}, paused: {paused}, checked: {checked}, panic: {panic}, action: {action}, pending: {pending}, serial: {serial}, resize: {}, count: {}, stopped: {}, sent: {}, stamp: {}, resumed: {}, epoch: {}, begun: {})",
            s.awaiting_resize, s.idle, s.paused, s.delivered, s.last_update_ns, s.last_resumed_ns, s.generation, s.begun);
    }
}
