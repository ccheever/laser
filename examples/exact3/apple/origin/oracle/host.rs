// Additional native probes run unchanged against both implementations.
#[cfg(not(feature = "startup-probe"))]
#[test]
fn ao_samples_host() {
    use exact_engine_api::Metrics;
    use exact_scene::{MeasureParagraph, MeasureRun};
    use std::sync::mpsc;
    type Tx = mpsc::Sender<isize>;
    unsafe extern "C" fn measure(
        _: *const MeasureRun,
        _: usize,
        _: *const MeasureParagraph,
        _: *const u8,
        _: usize,
        _: f32,
        out: *mut Metrics,
    ) {
        *out = Metrics {
            width: 40.,
            height: 22.,
            baseline: 17.,
        };
    }
    extern "C" fn signal(ctx: *mut c_void, id: isize) {
        unsafe {
            let _ = (*ctx.cast::<Tx>()).send(id);
        }
    }
    extern "C" fn release(ctx: *mut c_void) {
        unsafe {
            let _ = Box::from_raw(ctx.cast::<Tx>()).send(-1);
        }
    }
    let app = crate::startup_tests::notebook_app();
    for case in 0..3 {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let file = dir.join("origin.plan");
        if case != 0 {
            std::fs::write(&file, &app.envelope).unwrap();
        }
        let env = CString::new(file.to_str().unwrap()).unwrap();
        let path = CString::new(dir.join("store").to_str().unwrap()).unwrap();
        let (tx, rx) = mpsc::channel::<isize>();
        unsafe {
            let raw = exact_origin_begin(
                env.as_ptr(),
                path.as_ptr(),
                402.,
                750.,
                17.,
                measure,
                73,
                Box::into_raw(Box::new(tx)).cast(),
                signal,
                release,
            );
            let mut session = ptr::null_mut();
            let mut trace = Vec::new();
            if case == 0 {
                for _ in 0..2 {
                    assert!(matches!(
                        exact_origin_pump(raw, &mut session),
                        Pumped::Refused
                    ));
                    assert!(session.is_null());
                    let error = std::fs::read(&file).unwrap_err();
                    let expected = StartRefused {
                        name: String::new(),
                        path: dir.join("store"),
                        why: Why::Envelope(format!("{error}; embed origin.plan and rebuild")),
                    };
                    assert_eq!(
                        CStr::from_ptr(exact_origin_message(raw)).to_bytes(),
                        expected.message().as_bytes()
                    );
                    assert!(matches!(exact_origin_retry(raw), RetryAt::Never));
                }
                trace.extend([2, 2]);
            } else {
                assert!(exact_origin_deadline_ns(raw) <= 2_000_000_000);
                trace.push(0);
                if case == 2 {
                    loop {
                        match exact_origin_pump(raw, &mut session) {
                            Pumped::Waiting => {
                                assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), 73)
                            }
                            Pumped::Ready => break,
                            Pumped::Refused => {
                                panic!("{:?}", CStr::from_ptr(exact_origin_message(raw)))
                            }
                        }
                    }
                    assert!(!session.is_null());
                    trace.push(1);
                }
            }
            exact_origin_drop(raw);
            if !session.is_null() {
                exact_origin_session_pump(session);
                exact_origin_post_released(session);
                crate::presentation::exact_origin_view_free(session);
            }
            while rx.recv_timeout(Duration::from_secs(10)).unwrap() != -1 {}
            assert!(matches!(
                rx.recv_timeout(Duration::from_secs(1)),
                Err(mpsc::RecvTimeoutError::Disconnected)
            ));
            trace.push(4);
            println!(
                "AO attempt {}",
                trace
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
}
