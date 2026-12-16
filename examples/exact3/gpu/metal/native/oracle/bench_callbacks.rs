// One SDK double per completed handler. Hold the registration and the
// delivery in the same timed interval, including allocation and release.
fn sample(register: fn(Arc<AtomicBool>) -> CompletedHandler, n: u64) -> u128 {
    let register = std::hint::black_box(register);
    let start = std::time::Instant::now();
    let mut delivered = 0u64;
    for i in 0..n {
        let status = std::hint::black_box(4 + (i & 1));
        let cmd = &ProtocolObject(status) as &Cmd;
        let flag = Arc::new(AtomicBool::default());
        let block = register(flag.clone());
        block(NonNull::from(cmd));
        let observed = flag.load(Ordering::Acquire);
        assert_eq!(observed, status == 4);
        delivered += u64::from(observed);
    }
    assert_eq!(delivered, n / 2);
    start.elapsed().as_nanos()
}

fn main() {
    let register = match std::env::args().nth(1).as_deref() {
        Some("rust") => reference::presenting_completion,
        Some("k") => adapter::presenting_completion,
        _ => panic!("expected rust or k"),
    };
    sample(register, 10_000);
    println!("{}", sample(register, 250_000));
}
