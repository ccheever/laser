use exact_pkg_oauth::{native::*, *};
mod emit;
use emit::*;
fn pkce(s: &str) {
    let call = format!(
        "oa_pkce_s256_challenge(verifier: {}, edit dst: dst.as_mut_slice())",
        lit(s)
    );
    match pkce_s256_challenge(s) {
        Ok(v) => emit("pkce", call, v),
        Err(OAuthError::InvalidPkce(_)) => reject("bad_pkce", call),
        _ => unreachable!(),
    }
}
fn reject(name: &str, call: String) {
    use std::cell::Cell;
    thread_local! {static ID: Cell<u32>=const{Cell::new(0)};}
    let n = ID.with(|c| {
        c.set(c.get() + 1);
        c.get()
    });
    println!("pub fn test_{name}_{n}() -> bool:\n  var dst: FixedArray[u8, 256]=fixed_new()\n  return {call}==-2");
}
fn main() {
    let src = include_str!("../src/tests.rs");
    let rfc = src.split('"').find(|s| s.starts_with("dBjftJeZ")).unwrap();
    pkce(rfc);
    for n in [0, 42, 43, 127, 128, 129] {
        pkce(&"~".repeat(n));
    }
    pkce(&"!".repeat(43));
    let mut seed = 455u32;
    for n in [0, 1, 2, 3, 4, 32, 55, 56, 63, 64, 65, 128] {
        let bytes: Vec<_> = (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect();
        let text = base64url_encode(&bytes);
        emit(
            "encode",
            format!(
                "oa_base64url_encode(s: {}, edit dst: dst.as_mut_slice())",
                lit(&bytes)
            ),
            &text,
        );
        emit(
            "decode",
            format!(
                "oa_base64url_decode(s: {}, edit dst: dst.as_mut_slice())",
                lit(&text)
            ),
            base64url_decode(&text).unwrap(),
        );
        emit(
            "derive",
            format!(
                "oa_derive_pkce_verifier(seed: {}, edit dst: dst.as_mut_slice())",
                lit(&bytes)
            ),
            derive_pkce_verifier(&bytes),
        );
    }
    for text in ["a", "-==_", "____", "==Zg==", "?", "+", "/", "é"] {
        let call = format!(
            "oa_base64url_decode(s: {}, edit dst: dst.as_mut_slice())",
            lit(text)
        );
        match base64url_decode(text) {
            Ok(v) => emit("pad", call, v),
            Err(_) => reject("bad64", call),
        }
    }
    for (a, b) in [
        ("", ""),
        ("a", "b"),
        ("a", "aa"),
        ("aaaa", "baaa"),
        ("state-a", "state-a"),
    ] {
        check(
            "eq",
            format!(
                "oa_constant_time_state_eq(a: {}, b: {})=={}",
                lit(a),
                lit(b),
                constant_time_state_eq(a, b)
            ),
        );
    }
    emit(
        "schema",
        "oa_schema(edit dst: dst.as_mut_slice())".into(),
        serde_json::to_vec(&schema()).unwrap(),
    );
}
