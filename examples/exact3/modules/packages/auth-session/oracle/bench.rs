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
    println!("{elapsed} {checksum}");
}
