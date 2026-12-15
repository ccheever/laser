use std::hint::black_box;
fn main() {
    let cases = [
        "localhost:8123",
        "LOCALHOST",
        "evil.example",
        "[::1]:8123",
        "127.0.0.1",
        "localhost:1",
        "127.0.0.1:65536",
        "localhost:0008123",
    ];
    let started = std::time::Instant::now();
    let mut accepted = 0u64;
    for _ in 0..100_000 {
        for case in cases {
            let s = black_box(case);
            let port = black_box(8123u16);
            #[cfg(native)]
            let ok = ls_authority(s.as_bytes(), port.into()).unwrap();
            #[cfg(not(native))]
            let ok = host_is_loopback(s, port);
            accepted += black_box(ok) as u64;
        }
    }
    println!("{} {accepted}", started.elapsed().as_nanos());
}
