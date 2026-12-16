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
    }
}
