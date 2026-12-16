// The launch oracle supplies synchronous host calls. Exercise the
// production compiler mutex separately with an actual thread handoff.
#[test]
fn queued_across_threads() {
    let cx = Context::new();
    let compiler = cx.compiler();
    let mut tickets = Vec::new();
    for i in 0..64u64 {
        let handles = [i + (1 << 42), i + 2, i + 3, 0];
        let ticket = compiler.with_session(|rows| rows.schedule(0, &handles).unwrap());
        assert_ne!(ticket, 0);
        tickets.push((ticket, handles));
    }
    let worker = compiler.clone();
    let started = Arc::new(std::sync::Barrier::new(2));
    std::thread::scope(|scope| {
        let gate = started.clone();
        let data = &tickets;
        let task = scope.spawn(move || {
            gate.wait();
            for &(ticket, handles) in data.iter().rev().step_by(2) {
                let mut out = [0; 4];
                assert!(worker.with_session(|s| s.dispatch(0, ticket, 1, &mut out).unwrap()));
                assert_eq!(out, handles);
            }
        });
        started.wait();
        for &(ticket, _) in tickets.iter().step_by(2) {
            assert!(compiler.with_session(|s| s.dispatch(0, ticket, 0, &mut []).unwrap()));
        }
        task.join().unwrap();
    });
    for (ticket, _) in tickets {
        assert!(!compiler.with_session(|s| s.dispatch(0, ticket, 1, &mut [0; 4]).unwrap()));
    }
}

use worker_bridge::compiler::host::Session;

#[test]
fn product_growth() {
    let cx = Context::new();
    cx.compiler().with_session(outstanding_products);
}
