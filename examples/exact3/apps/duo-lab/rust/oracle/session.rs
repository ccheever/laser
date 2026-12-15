// Exercise every export through foreign byte loans and compare whole replies.
fn main() {
    use exact_logic_abi::{activate_request, call_request, metadata_request};
    let session = exact_logic_create();
    assert_ne!(session, 0);
    assert_eq!(exact_logic_abi(), 12);
    assert_eq!(exact_logic_stateless(), 1);
    assert_eq!(exact_logic_alloc(u32::MAX), 0);
    let mut requests = vec![metadata_request(), activate_request()];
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
        for request in requests {
            let n = request.len() as u32;
            let p = exact_logic_alloc(n);
            assert_ne!(p, 0);
            std::ptr::copy_nonoverlapping(request.as_ptr(), p as *mut u8, n as usize);
            assert_eq!(exact_logic_call(session, p, n), 0);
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
    }
}
