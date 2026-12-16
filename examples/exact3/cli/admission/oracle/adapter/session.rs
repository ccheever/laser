// Handle zero pins the argument tuple and the returned provider value for
// one synchronous call. No callback retains a reference to that tuple.
fn check_provider<T>(target: &str, source: bool, run: impl FnOnce(u32, u32) -> (T, bool)) -> T {
    let mut req = k::CliRequest::default();
    assert_eq!(
        k::xcli_session_call(&mut req, 0, target.as_bytes(), source).unwrap(),
        4
    );
    assert_eq!(req.handle, 0);
    let (value, refused) = run(req.op, req.flags);
    let reply = k::CliCompletion {
        session: req.session,
        generation: req.generation,
        sequence: req.sequence,
        result: 0,
        errno: u32::from(refused),
        ..Default::default()
    };
    let done = k::xcli_session_done(&mut req, &reply).unwrap();
    assert_eq!(
        (done.status, done.value, done.progress),
        (reply.errno, 0, 1)
    );
    value
}
