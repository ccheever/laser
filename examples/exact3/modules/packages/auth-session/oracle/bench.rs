use exact_pkg_auth_session::*;
use std::hint::black_box;
fn main() {
    let start = std::time::Instant::now();
    let mut checksum = 0;
    for _ in 0..10000 {
        let r = verify_callback_redirect(
            black_box("http://127.0.0.1/auth/cb"),
            black_box("state-dyn"),
            black_box("http://127.0.0.1:54321/auth/cb?code=c-dyn&state=state-dyn"),
        )
        .unwrap();
        checksum += black_box(r).code.unwrap().len();
    }
    let elapsed = start.elapsed().as_nanos();
    // wait4 would include the launcher's pre-exec maximum.
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let peak = status
        .lines()
        .find(|l| l.starts_with("VmHWM:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("0");
    println!("{elapsed} {checksum} {peak}");
}
