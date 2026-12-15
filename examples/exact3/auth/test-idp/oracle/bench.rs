use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use sha2::{Digest, Sha256};
include!(concat!(env!("K_ABI"), "/auth.rs"));
const INPUT: &[u8] = b"this_is_a_verifier_with_at_least_43_characters";
fn rust() -> Vec<u8> {
    URL_SAFE_NO_PAD
        .encode(Sha256::digest(std::hint::black_box(INPUT)))
        .into_bytes()
}
fn k() -> Vec<u8> {
    let mut dst = vec![0; 43];
    assert!(ffi::id_challenge(std::hint::black_box(INPUT), &mut dst).unwrap());
    dst
}
fn main() {
    measure("pkce", 20000, rust, k)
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
