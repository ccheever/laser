use std::hint::black_box;
fn main() {
    let use_k = std::env::args().nth(1).unwrap() == "k";
    let t = std::time::Instant::now();
    let mut count = 0u64;
    for _ in 0..20000 {
        let raw = black_box("fresh-random-nonce-0123456789");
        let s = if use_k {
            let mut dst = vec![0; 64];
            assert_eq!(
                k::si_hash_nonce_sha256_hex(raw.as_bytes(), &mut dst).unwrap(),
                0
            );
            String::from_utf8(dst).unwrap()
        } else {
            exact_pkg_sign_in::hash_nonce_sha256_hex(raw).unwrap()
        };
        count += black_box(s).bytes().map(u64::from).sum::<u64>();
    }
    println!("{} {}", t.elapsed().as_nanos(), count);
}
