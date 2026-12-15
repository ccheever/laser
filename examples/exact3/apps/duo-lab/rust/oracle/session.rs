#[cfg(observe)]
static K_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

// Exercise every export through foreign byte loans and compare whole replies.
fn main() {
    use exact_logic_abi::{activate_request, call_request, metadata_request};
    let session = exact_logic_create();
    assert_ne!(session, 0);
    assert_eq!(exact_logic_abi(), 12);
    assert_eq!(exact_logic_stateless(), 1);
    assert_eq!(exact_logic_alloc(u32::MAX), 0);
    let mut requests = vec![metadata_request(), activate_request()];
    #[cfg(observe)]
    let non_queries = requests.len();
    let store = exact_data_seam::Store::new("", []);
    for s in [
        "arrangementSupport",
        "items",
        "imageRows",
        "document",
        "feed",
        "keyboardRows",
        "other",
    ] {
        requests.push(call_request(None, &store, s, &[], None).unwrap());
    }
    requests.push(call_request(None, &store, "feed", &[Value::Unit], None).unwrap());
    // SAFETY: only pointers and sizes returned by this instance are used.
    // Each input is exclusively owned until release. Copy replies before re-entry.
    unsafe {
        let mut output = Vec::new();
        #[cfg(observe)]
        let mut missing = Vec::new();
        for (index, request) in requests.into_iter().enumerate() {
            #[cfg(observe)]
            let before = K_CALLS.load(std::sync::atomic::Ordering::Relaxed);
            let n = request.len() as u32;
            let p = exact_logic_alloc(n);
            assert_ne!(p, 0);
            std::ptr::copy_nonoverlapping(request.as_ptr(), p as *mut u8, n as usize);
            assert_eq!(exact_logic_call(session, p, n), 0);
            #[cfg(observe)]
            if index >= non_queries
                && K_CALLS.load(std::sync::atomic::Ordering::Relaxed) != before + 1
            {
                missing.push(index);
            }
            exact_logic_dealloc(p, n);
            let m = exact_logic_output_len(session);
            let ptr = exact_logic_output(session);
            output.extend_from_slice(&m.to_le_bytes());
            output.extend_from_slice(std::slice::from_raw_parts(ptr as *const u8, m as usize));
            assert_eq!(exact_logic_call(session, 0, 0), 1);
            assert_eq!(exact_logic_output_len(session), m);
            assert_eq!(exact_logic_output(session), ptr);
        }
        exact_logic_destroy(session);
        std::fs::write("session.bytes", output).unwrap();
        #[cfg(observe)]
        assert!(
            missing.is_empty(),
            "missing K call: duo_answer at requests {missing:?}"
        );
    }
}
