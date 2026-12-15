use ce_windows::operation as op;
type Completion = Result<(u64, u64), u32>;

// Each synchronous call, including a reentrant call, owns a distinct frame.
// Only the outstanding request can complete. Rust guards also unwind on panic.
fn drive(
    job: u32,
    arg: u64,
    mut host: impl FnMut(u32, u32, u32) -> Completion,
) -> Result<u64, u32> {
    static OWNER: AtomicU64 = AtomicU64::new(1);
    let token = OWNER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut f = [0; 15];
    let mut request = k::ce_windows_begin(&mut f, token, job, arg).unwrap();
    while request != 0 {
        assert_ne!(request, 255);
        let (serial, epoch, handle) = (f[0], f[1], f[3] as u32);
        let (status, value, other) = match host(request, handle, f[4] as u32) {
            Ok((v, n)) => (0, v, n),
            Err(s) => (s, 0, 0),
        };
        request =
            k::ce_windows_complete(&mut f, serial, epoch, request, handle, status, value, other)
                .unwrap();
    }
    match f[12] {
        0 => Ok(f[8]),
        code => Err(code as u32),
    }
}
