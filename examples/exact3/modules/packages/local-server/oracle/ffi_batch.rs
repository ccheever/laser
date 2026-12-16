// Compiled twice, against Rust's exports and in the integrated adapter test.
// The reference emits one row per input. A row contains only refusal statuses
// and slot state, never a pointer or an OS-dependent ephemeral port.
use std::ptr::null_mut;
use Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeBindLoopback as bind;
use Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeCloseListener as close;
use Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeCreateSession as create;
use Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeDestroySession as destroy;
use Java_exact_modules_exact_1local_1server_JniLocalServerBridge_nativeListenerPort as lookup;

fn batch(reference: Option<&[u8]>) -> Vec<u8> {
    let mut rows = Vec::new();
    for (i, input) in ffi_inputs().enumerate() {
        let (live, host, port, id) = input;
        let expected = reference.map(|bytes| &bytes[6*i..6*i+6]);
        let mut answer = |j: usize, value: i64| {
            let byte = i8::try_from(value).unwrap() as u8;
            if let Some(row) = expected {
                assert_eq!(byte as i8, row[j] as i8, "ABI answer {input:?} column {j}");
            }
            rows.push(byte);
        };
        // SAFETY: the reference and adapter ignore the JNI environment/class.
        // Every pointer is null or a live handle/record owned by this iteration.
        // No bind can succeed and each session is destroyed exactly once.
        unsafe {
            let java = create(null_mut(), null_mut());
            assert_ne!(java, 0);
            path("nativeCreateSession", &["ls_ffi:0"], input);
            let h = if live { java } else { 0 };
            answer(0, bind(null_mut(), null_mut(), h, host, port));
            path("nativeBindLoopback", &["ls_ffi:1", "ls_jni"], input);
            answer(1, lookup(null_mut(), null_mut(), h, id).into());
            path("nativeListenerPort", if !live {
                &["ls_ffi:2", "ls_jni"]
            } else if id < 0 {
                &["ls_id_ok", "ls_ffi:2", "ls_jni"]
            } else {
                &["ls_id_ok", "ls_ffi:2", "ls_guard", "ls_lookup", "ls_status", "ls_jni"]
            }, input);
            answer(2, close(null_mut(), null_mut(), h, id).into());
            path("nativeCloseListener", if !live {
                &["ls_ffi:3"]
            } else if id < 0 {
                &["ls_id_ok", "ls_ffi:3"]
            } else {
                &["ls_id_ok", "ls_ffi:3", "ls_guard", "ls_close", "ls_table",
                  "ls_close", "ls_table", "ls_close", "ls_status"]
            }, input);
            destroy(null_mut(), null_mut(), java);
            let drop_path = &["ls_ffi:4", "ls_guard", "ls_session", "ls_session"];
            path("nativeDestroySession", drop_path, input);

            let mut slot = exact_local_server_session_create();
            assert!(!slot.is_null());
            path("exact_local_server_session_create", &["ls_ffi:0"], input);
            let ptr = if live { slot } else { null_mut() };
            let marker = ExactListenerRecord { listener_id: !0, port: 41, family: 99 };
            let mut record = marker;
            let out = if i % 4 == 3 { null_mut() } else { &mut record };
            let code = 3 + ((host as u32) % 253) as u8;
            answer(3, exact_local_server_bind_loopback(ptr, code, port as u16, out) as i64);
            assert_eq!(record, marker, "record changed for {input:?}");
            path("exact_local_server_bind_loopback", &["ls_ffi:1"], input);
            answer(4, exact_local_server_close_listener(ptr, id as u64) as i64);
            path("exact_local_server_close_listener", if live {
                &["ls_ffi:3", "ls_guard", "ls_close", "ls_table", "ls_close",
                  "ls_table", "ls_close", "ls_status"]
            } else {
                &["ls_ffi:3"]
            }, input);
            exact_local_server_session_destroy(&mut slot);
            answer(5, i64::from(slot.is_null()));
            assert!(slot.is_null());
            path("exact_local_server_session_destroy", drop_path, input);
        }
    }
    if let Some(bytes) = reference {
        assert_eq!(rows.len(), bytes.len());
    }
    rows
}
