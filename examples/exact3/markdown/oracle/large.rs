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
