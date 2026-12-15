use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use exact_auth_test_idp::IdpConfig;
use sha2::{Digest, Sha256};
fn main() {
    let _config = IdpConfig::default();
    let test = include_str!("../tests/protocol.rs");
    let verifier = test
        .split("const VERIFIER: &str = \"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let mut seed = 39u32;
    for (i, n) in [0, 42, 43, 55, 56, 64, 128, 129, verifier.len()]
        .into_iter()
        .enumerate()
    {
        let mut v: String = (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (b'a' + (seed % 26) as u8) as char
            })
            .collect();
        if n == verifier.len() {
            v = verifier.to_string()
        }
        let expected = URL_SAFE_NO_PAD.encode(Sha256::digest(&v));
        println!("pub fn test_id_challenge_{i}() -> bool:\n\tvar dst: FixedArray[u8, 43]=fixed_new()\n\tif not id_challenge(verifier: b\"{v}\", edit dst: dst.as_mut_slice()): return false\n\treturn dst.as_slice().eq_at(0, b\"{expected}\")");
    }
}
