// Exercise the Arc<Compiler> and turn guard on both sides. A barrier
// inside the scripted driver keeps both calls in flight until both have
// passed the compiler's rendezvous. Either thread may begin first.
#[test]
fn compiler_overlap() {
    use pipelines::Turn;
    let cx = Context::new();
    let compiler = cx.compiler();
    cx.meet_pipeline_calls(2, std::time::Duration::from_secs(30));
    std::thread::scope(|scope| {
        let c = compiler.clone();
        let barrier = Arc::new(std::sync::Barrier::new(2));
        OVERLAP.set(Some(barrier.clone()));
        let other = scope.spawn(move || {
            OVERLAP.set(Some(barrier));
            SCRIPT.set((0, 0));
            drop(c.warm(Default::default()).unwrap());
            assert_eq!(LOG.take(), [2, 4]);
        });
        SCRIPT.set((0, 0));
        drop(compiler.create(Default::default()).unwrap());
        assert_eq!(LOG.take(), [1, 4]);
        other.join().unwrap();
    });
    let calls = cx.pipeline_calls();
    assert_eq!(calls.len(), 2);
    assert_ne!(calls[0].thread, calls[1].thread);
    assert_ne!(calls[0].warm, calls[1].warm);
    let mut beside = [calls[0].beside, calls[1].beside];
    beside.sort();
    assert_eq!(beside, [1, 2]);
    for call in &calls {
        assert_eq!(call.cpus.is_some(), pipelines::cpu().is_some());
        if !call.warm {
            assert_eq!(cx.pipeline_call_ms(), call.nanos as f64 / 1e6)
        }
    }
    assert_eq!(compiler.live(), [0; 2]);
    assert_eq!(cx.warming_calls(), 1);
    assert_eq!(cx.live_pipelines(), 0);

    // Loss and refusal in both return orders, as in launch_tests.
    for results in [[-1, -4], [-4, -1], [-4, -4]] {
        for first in [0, 1] {
            let compiler = cx.compiler();
            let guard = compiler.turn(Turn::First);
            let (send, recv) = std::sync::mpsc::channel();
            let said = std::sync::Mutex::new(Vec::new());
            std::thread::scope(|scope| {
                let c = compiler.clone();
                let returned = &said;
                let second = scope.spawn(move || {
                    send.send(()).unwrap();
                    let _held = c.turn(Turn::Second);
                    returned
                        .lock()
                        .unwrap()
                        .push((1 - first, results[1 - first]));
                });
                recv.recv().unwrap();
                drop(compiler.turn(Turn::Free));
                said.lock().unwrap().push((first, results[first]));
                drop(guard);
                second.join().unwrap();
            });
            assert_eq!(
                *said.lock().unwrap(),
                [(first, results[first]), (1 - first, results[1 - first])]
            );
        }
    }
}
