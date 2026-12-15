// The opposite sides of the former ABI cutoffs are successful Rust requests.
#[test]
fn wide_limits() {
    for s in ["x", "hello world\n\nfoo bar\n\n\x60\x60\x60rs\ncode\n\x60\x60\x60\n| a | b |\n| - | - |\n| 1 | 2 |"] {
        for n in [u32::MAX as usize, u32::MAX as usize+1, usize::MAX] {
            assert_eq!(format!("{:?}",stock::segments(s,n)),format!("{:?}",port::segments(s,n)));
            assert_eq!(format!("{:?}",stock::segments_with_fences(s,n)),format!("{:?}",port::segments_with_fences(s,n)));
        }
    }
}
#[test]
fn large_plain() {
    for n in [11_184_768, 11_184_767, 11_184_769] {
        let s = "a".repeat(n);
        assert!(stock::plain(&s) == port::plain(&s), "plain {n}");
    }
}
#[test]
fn large_json() {
    let s = "\0".repeat(12_000_000);
    let (mut a, mut b) = (String::from("prefix"), String::from("prefix"));
    stock::wire::json_string(&mut a, &s);
    port::wire::json_string(&mut b, &s);
    assert!(a == b, "JSON escaping at 12 MB");
}

mod raw {
    include!(concat!(env!("D"), "/k/md.rs"));
}

// A regression to allocating per-byte parser tables on ordinary lines must
// fail even on fast hardware. A caller can reuse dirty scratch.
#[test]
fn small_loan() {
    let s = "Alpha 9 | beta ".repeat(600_000);
    let mut w = [u32::MAX; 64];
    for op in [1, 2, 3, 5, 6, 13, 14] {
        assert_eq!(
            raw::md_request(op, 1, 5, s.as_bytes(), b"", b"[]", b"[]", 0, &mut w),
            Ok(0)
        );
        let out =
            String::from_utf8(w[3..w[0] as usize].iter().map(|&v| v as u8).collect()).unwrap();
        match op {
            3 => assert_eq!(out, "lpha"),
            5 | 6 => assert_eq!(out, "T0:9000000:"),
            _ => assert_eq!(
                out,
                format!(
                    "{{\"p\":[[0,9000000,0,0,0,0]],\"s\":[],\"h\":[],\"r\":[]}}{}",
                    if op <= 2 { "0:;;;;" } else { "" }
                )
            ),
        }
    }
}

#[test]
fn large_structured() {
    let s = "# title\n\n".to_owned() + &"π word ".repeat(1_500_000) + " **b**\n\n> c";
    assert!(stock::plain(&s) == port::plain(&s));
    assert_eq!(stock::wire::style(&s, None), port::wire::style(&s, None));
}

#[test]
fn audit_paragraph() {
    for n in [1_000_000, 16_000_000, 80_000_000, 256_000_000] {
        let input = "*a*\n".repeat(n / 4);
        let expected = stock::plain(&input);
        assert_eq!(expected.len(), n / 2);
        eprintln!("stock plain {n} -> {}", expected.len());
        let actual = port::plain(&input);
        assert!(actual == expected, "plain differs at {n} bytes");
        eprintln!("matched plain {n} -> {}", actual.len());
    }
}
