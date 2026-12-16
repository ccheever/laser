// Only in the control binary. First run the unmodified adapter. Then
// substitute one Rust result at each dynamic decision in the same case.
thread_local! {
    static RUN: std::cell::RefCell<Option<(usize, Vec<String>)>> = const { std::cell::RefCell::new(None) };
}
fn replace_decision(label: String) -> bool {
    RUN.with_borrow_mut(|run| match run {
        Some((target, events)) => {
            events.push(label);
            events.len() == *target
        }
        None => false,
    })
}

pub(crate) fn sweep(name: &str, test: impl Fn() + std::panic::RefUnwindSafe) {
    let attempt = |target| {
        RUN.set(Some((target, Vec::new())));
        let failed = std::panic::catch_unwind(&test).is_err();
        let (_, trace) = RUN.take().unwrap();
        (failed, trace)
    };
    let (failed, trace) = attempt(0);
    assert!(!failed && !trace.is_empty(), "{name}: baseline {trace:?}");
    for i in 1..=trace.len() {
        let (failed, changed) = attempt(i);
        assert_eq!(changed.get(..i), Some(&trace[..i]), "{name} unstable at {i}");
        assert!(failed, "{name} ignored decision {i}: {}", trace[i-1]);
        eprintln!("K_BRANCH {name} {i} {}", trace[i-1]);
    }
}

pub(crate) fn decision_count() -> usize {
    RUN.with_borrow(|r| r.as_ref().map_or(0, |(_,events)| events.len()))
}
