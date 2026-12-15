include!(concat!(env!("K_ABI"), "/oauth.rs"));
fn rust() -> Vec<u8> {
    exact_auth_oauth::account_key(std::hint::black_box("https://issuer.test"), "alice").into_bytes()
}
fn k() -> Vec<u8> {
    let mut dst = vec![0; 64];
    assert!(ffi::oa_account_key(
        std::hint::black_box(b"https://issuer.test"),
        b"alice",
        &mut dst
    )
    .unwrap());
    dst
}
fn main() {
    measure("account_key", 20000, rust, k)
}
fn measure(name: &str, loops: usize, rust: fn() -> Vec<u8>, k: fn() -> Vec<u8>) {
    let expected = rust();
    assert_eq!(expected, k());
    for round in 0..8 {
        let mut pair = [0; 2];
        for j in 0..2 {
            let index = (round + j) % 2;
            let f = [rust, k][index];
            let start = std::time::Instant::now();
            for _ in 0..loops {
                assert_eq!(std::hint::black_box(f()), expected);
            }
            pair[index] = start.elapsed().as_nanos();
        }
        println!("{name},{loops},{round},{},{}", pair[0], pair[1]);
    }
}
