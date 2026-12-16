// This runs inside the isolated adapter example. Generate expectations
// from the pinned model enum and the unmodified session host.
pub fn carrier_cases() {
    for &tag in Verdict::ALL {
        let want = format!("{tag:?}");
        assert_eq!(loans::verdict(tag), want);
        println!("pub fn test_carrier_verdict_{}() -> bool:", tag as u32);
        println!(
            "\treturn carrier_label(tag: {}, want: b\"{want}\")",
            tag as u32
        );
    }
    for (i, (a, b)) in [
        ("", ""),
        ("x", ""),
        ("", "x"),
        ("ab", "c"),
        ("a", "bc"),
        ("alpha", "bravo"),
    ]
    .into_iter()
    .enumerate()
    {
        let want = exact_session_host::revision_of(a.as_bytes(), b.as_bytes());
        println!("pub fn test_carrier_digest_{i}() -> bool:");
        println!("\treturn carrier_hash(a: b\"{a}\", b: b\"{b}\", want: b\"{want}\")");
    }
    // Deliberately fragment fields even when a normal loan would fit.
    let bytes: Vec<_> = (0..=255).collect();
    for i in 0..=256 {
        let (a, b) = bytes.split_at(i);
        for chunk in [1, 2, 3, 7, 16, 255, 256] {
            assert_eq!(
                loans::digest(a, b, chunk),
                exact_session_host::revision_of(a, b)
            );
        }
        for other in [a, b, &bytes[..0]] {
            let (x, y) = loans::compare(a, other);
            assert_eq!(x == y, a == other);
        }
    }
    let mut a = vec![0; 16_777_217];
    let b = a.clone();
    assert_eq!(loans::compare(&a, &b), (b"".as_slice(), b"".as_slice()));
    a[16_777_216] = 1;
    let (x, y) = loans::compare(&a, &b);
    assert_ne!(x, y);
    for reason in 1..=19 {
        for fix in [true, false] {
            let fields = ["a\x01猫", "\x02name", "β\x03"];
            assert_eq!(
                loans::message(reason, fix, fields, 1),
                text(reason, fix, fields[0], fields[1], fields[2], 1)
            );
        }
    }
}
