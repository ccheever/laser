// Exercise the same poison recovery as the exports without unwinding
// through a foreign C boundary when the binding gives a wrong command.
#[test]
fn recovers_poisoned_session() {
    let lock = Mutex::new(37);
    let poisoned = Err(std::sync::PoisonError::new(lock.lock().unwrap()));
    assert_eq!(*guard(-3, poisoned), 37);
}

#[test]
fn bind_refusals() {
    use std::ptr::null_mut;
    let mut handle = exact_local_server_session_create();
    let mut record = ExactListenerRecord::default();
    // SAFETY: nulls exercise the documented refusal paths. The one live
    // handle and output slot remain valid until the final destroy.
    unsafe {
        assert_eq!(
            exact_local_server_bind_loopback(null_mut(), 0, 0, &mut record),
            Status::NullHandle
        );
        assert_eq!(
            exact_local_server_bind_loopback(handle, 0, 0, null_mut()),
            Status::NullRecord
        );
        assert_eq!(
            exact_local_server_bind_loopback(handle, 3, 0, &mut record),
            Status::NonLoopbackHost
        );
        for (host, port, expected) in [
            (-1, 0, -3),
            (256, 0, -3),
            (0, -1, -3),
            (0, 65536, -3),
            (255, 0, -2),
        ] {
            let status = Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeBindLoopback(
                null_mut(), null_mut(), handle as i64, host, port,
            );
            assert_eq!(status, expected, "host={host} port={port}");
        }
        exact_local_server_session_destroy(&mut handle);
        assert!(handle.is_null());
    }
}

#[test]
fn ffi_branches() {
    use crate::k::{decision_count, sweep};
    use std::ptr::null_mut;
    use Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeBindLoopback as bind_java;
    use Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeCloseListener as close_java;
    use Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeListenerPort as port_java;
    use Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeCreateSession as create_java;
    use Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeDestroySession as destroy_java;

    sweep("refusal", bind_refusals);
    // SAFETY: these callers retain each live handle until destroy. Null
    // arguments appear only where the API defines their behavior.
    sweep("null", || unsafe {
        assert_eq!(exact_local_server_close_listener(null_mut(), 0), Status::NullHandle);
        assert_eq!(bind_java(null_mut(), null_mut(), 0, 0, 0), -1);
        assert_eq!(port_java(null_mut(), null_mut(), 0, 1), -1);
        assert_eq!(close_java(null_mut(), null_mut(), 0, 1), 1);
        destroy_java(null_mut(), null_mut(), 0);
        exact_local_server_session_destroy(null_mut());
    });
    sweep("failed_bind", || unsafe {
        let mut h = exact_local_server_session_create();
        (*h).session.lock().unwrap().destroy();
        let mut record = ExactListenerRecord::default();
        assert_eq!(exact_local_server_bind_loopback(h, 0, 0, &mut record), Status::BindFailed);
        assert_eq!(record, ExactListenerRecord::default());
        exact_local_server_session_destroy(&mut h);
        assert!(h.is_null());
    });
    for (name, host, poison) in [("ipv4",0,false), ("localhost",2,true)] {
        sweep(name, || unsafe {
            let mut h = exact_local_server_session_create();
            if poison {
                let _ = std::panic::catch_unwind(|| {
                    let _held = (*h).session.lock().unwrap();
                    panic!("poison");
                });
            }
            let mut record = ExactListenerRecord::default();
            assert_eq!(exact_local_server_bind_loopback(h, host, 0, &mut record), Status::Ok);
            assert_eq!((record.listener_id, record.family), (1, 4));
            assert_ne!(record.port, 0);
            assert_eq!(port_java(null_mut(), null_mut(), h as i64, 1), record.port as i32);
            assert_eq!(exact_local_server_close_listener(h, 1), Status::Ok);
            assert_eq!(exact_local_server_close_listener(h, 1), Status::UnknownListener);
            exact_local_server_session_destroy(&mut h);
            assert!(h.is_null());
            exact_local_server_session_destroy(&mut h);
        });
    }
    sweep("java", || unsafe {
        let h = create_java(null_mut(), null_mut());
        assert_eq!(bind_java(null_mut(), null_mut(), h, 0, 0), 1);
        assert!(port_java(null_mut(), null_mut(), h, 1) > 0);
        let start = decision_count();
        assert_eq!(port_java(null_mut(), null_mut(), h, 0), -4);
        assert_eq!(decision_count()-start, 5);
        let start = decision_count();
        assert_eq!(port_java(null_mut(), null_mut(), h, -1), -4);
        // Negative IDs must not acquire the lock or perform a lookup.
        assert_eq!(decision_count()-start, 3);
        let start = decision_count();
        assert_eq!(close_java(null_mut(), null_mut(), h, -1), 4);
        assert_eq!(decision_count()-start, 2);
        assert_eq!(close_java(null_mut(), null_mut(), h, 1), 0);
        let start = decision_count();
        assert_eq!(close_java(null_mut(), null_mut(), h, 1), 4);
        assert_eq!(decision_count()-start, 4);
        let start = decision_count();
        destroy_java(null_mut(), null_mut(), h);
        assert_eq!(decision_count()-start, 2);
    });
}

// Exercise both possible families and the typed error from the session
// independently of whether the host has IPv6 configured.
thread_local! { static BIND_COMPLETION: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }
#[test]
fn ffi_completions() {
    for (label, mode) in [("v6", 1), ("refused", 2)] {
        crate::k::sweep(label, || unsafe {
            let mut h = exact_local_server_session_create();
            let mut record = ExactListenerRecord::default();
            BIND_COMPLETION.set(mode);
            let status = exact_local_server_bind_loopback(h, 1, 0, &mut record);
            if mode == 1 {
                assert_eq!(status, Status::Ok);
                assert_eq!((record.listener_id, record.port, record.family), (19, 9999, 6));
            } else {
                assert_eq!(status, Status::NonLoopbackHost);
                assert_eq!(record, ExactListenerRecord::default());
            }
            exact_local_server_session_destroy(&mut h);
            assert!(h.is_null());
        });
    }
}
