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

#[test]
fn bounded_stream() {
    // One 16 KiB window, the output, and a small margin. The old
    // document-sized allocation would require 440 million words.
    let input = "*a*\n".repeat(2_000_000);
    let expected = stock::plain(&input);
    let mut work = vec![u32::MAX; expected.len() + 1_000_000];
    let request =
        |a, b, w: &mut [u32]| raw::md_request(3, a, b, input.as_bytes(), b"", b"", b"", 0, w);
    assert_eq!(request(0, u32::MAX, &mut work[..1_000_000]), Ok(1));
    assert_eq!(request(0, u32::MAX, &mut work), Ok(0));
    assert!(work[work[2] as usize..work[0] as usize]
        .iter()
        .copied()
        .eq(expected.bytes().map(u32::from)));
    // A short selection near EOF needs only a single reusable window.
    assert_eq!(request(7_999_996, 8_000_000, &mut work[..1_000_000]), Ok(0));
    assert_eq!(&work[work[2] as usize..work[0] as usize], &[97, 10]);
}

#[test]
fn window_boundaries() {
    let tags = [
        "*a\nb*",
        "~~a\nb~~",
        "a\n\n**b**",
        "x\r\n> a\r\n> b",
        "a|b\n-|-\nx|y\ns|t",
        "\x60a\nb\x60",
        "[label](a\n 'title')",
        "~~~rs\n**code**\n~~~\n",
        "~~~rs\n\n**code**\n",
        "# a\n\n- [x] b",
        "π😀\n\n---\n",
        "a\n![i](img)",
        "[^a]: x\n\n[^a]",
        "a\nb\nhttps://youtu.be/x",
        "> a\nb\n> c",
        "  a\n\tb\n",
    ];
    for len in [16383, 16384, 16385] {
        for tag in tags {
            let mut s = "p\n\n".to_owned();
            s.push_str(&"x".repeat(len - 3));
            s.push_str(tag);
            s.push_str("\n\n");
            s.push_str(&"*c*\r\n".repeat(3550));
            assert!(stock::plain(&s) == port::plain(&s), "{len} {tag:?}");
            for (a, b) in [(len as u32 - 2, len as u32 + 7), (u32::MAX, len as u32 + 1)] {
                let expected =
                    stock::plain_range(&s, stock::Range::new(a, b), &stock::Atoms::default());
                let actual = port::plain_range(&s, port::Range::new(a, b), &port::Atoms::default());
                assert!(actual == expected, "{len} {tag:?} {a}..{b}");
            }
        }
    }
}
