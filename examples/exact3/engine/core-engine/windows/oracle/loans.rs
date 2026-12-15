// Run the same trace with the stock engine, the negative control and
// the overlay. Include sessions on both sides of each radix boundary.
fn loan_trace() {
    let plan = exact_plan::builder::PlanBuilder::new(0, 0);
    let app = ExactApp::new(plan.plan().clone());
    let long = "a".repeat(65535) + "🌤/x";
    let order = Arc::new(Mutex::new(Vec::new()));
    let ids = [
        0,
        7,
        (1 << 30) - 1,
        1 << 30,
        1 << 36,
        1 << 42,
        1 << 48,
        1 << 54,
        1 << 60,
        u64::MAX,
    ];
    for &sid in ids.iter().rev() {
        let calls = order.clone();
        app.register_window(sid, Some(long.clone()), move || {
            calls.lock().unwrap().push(sid)
        });
    }
    assert_eq!(app.find_window_by_target(&long), Some(0));
    assert_eq!(app.find_window_by_target(&(long.clone() + "x")), None);
    app.update_window_target(0, Some("short".into()));
    assert_eq!(app.find_window_by_target(&long), Some(7));
    assert_eq!(app.broadcast_fence(7, long.clone()), 1);
    assert_eq!(app.fence_snapshot(), (1, long.clone()));
    assert_eq!(
        *order.lock().unwrap(),
        ids.iter().copied().filter(|s| *s != 7).collect::<Vec<_>>()
    );
    order.lock().unwrap().clear();
    for sid in ids {
        app.unregister_window(sid)
    }
    assert_eq!(app.window_count(), 0);
    assert_eq!(app.broadcast_fence(0, String::new()), 2);
    assert_eq!(app.fence_snapshot(), (2, String::new()));
    assert!(order.lock().unwrap().is_empty());
    for i in (0..1024).rev() {
        app.register_window(i, Some("z".repeat(257)), || {});
    }
    for i in 0..1023 {
        app.unregister_window(i)
    }
    assert_eq!(app.find_window_by_target(&"z".repeat(257)), Some(1023));
    app.unregister_window(1023);
    assert_eq!(app.window_count(), 0);
}
