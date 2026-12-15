use exact_module_receipts::*;
fn main() {
    let a = "a".repeat(64);
    let mut cases = vec![
        (a.clone(), a.clone()),
        (a.clone(), "b".repeat(64)),
        ("not-a-sha256".into(), "not-a-sha256".into()),
    ];
    for s in [
        "0".repeat(64),
        "f".repeat(64),
        "A".repeat(64),
        "g".repeat(64),
        "a".repeat(63),
        "b".repeat(65),
    ] {
        cases.push((s.clone(), s));
    }
    let mut seed = 213u32;
    for _ in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut b = a.clone();
        b.replace_range((seed as usize % 64)..=(seed as usize % 64), "c");
        cases.push((a.clone(), b));
    }
    for (i, (s, b)) in cases.into_iter().enumerate() {
        let pin = ExternalPackagePin {
            package_id: "acme-map-view".into(),
            source_registry: "npm".into(),
            pinned_sha256: s.clone(),
            publisher_signature: None,
        };
        let code = match verify_decentralized_digest_pin(&pin, &b) {
            Ok(()) => 0,
            Err(e) if e.contains("must be") => 1,
            Err(e) if e.contains("mismatch") => 2,
            Err(e) => panic!("{e}"),
        };
        println!(
            "pub fn test_pin_{i}() -> bool:\n  return rc_pin(pin: b{s:?}, actual: b{b:?})=={code}"
        );
    }
}
