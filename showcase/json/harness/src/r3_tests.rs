//! [inferred] Directed coverage for J6's new decimal and grouped-control paths.
use crate::{Arm, Engine, padded};
unsafe extern "C" {
    fn json_r3_test_digits(src: *const u8, n: usize, w: *mut u64, digits: *mut usize) -> usize;
}
#[test]
fn swar_all_alignments_and_lengths_0_through_20() {
    let mut seed = 0x739b_512f_3984_8e17u64;
    for alignment in 0..64 {
        for len in 0..=20 {
            for pattern in 0..32 {
                let text: Vec<u8> = (0..len)
                    .map(|i| {
                        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                        if pattern == 0 || (pattern == 1 && i < len / 2) {
                            b'0'
                        } else {
                            b'0' + (seed >> 32) as u8 % 10
                        }
                    })
                    .collect();
                let content = padded(&text, [0, u64::MAX, 0x3535_3535_3535_3535][pattern % 3], 0);
                let mut buf = vec![0; len + 128];
                let offset = (alignment + 64 - (buf.as_ptr() as usize & 63)) % 64;
                buf[offset..offset + content.len()].copy_from_slice(&content);
                let src = &buf[offset..offset + content.len()];
                assert_eq!(src.as_ptr() as usize & 63, alignment);
                let (mut value, mut digits) = (0, 0);
                let end =
                    unsafe { json_r3_test_digits(src.as_ptr(), len, &mut value, &mut digits) };
                let significant = text
                    .iter()
                    .position(|&c| c != b'0')
                    .map_or(&[][..], |i| &text[i..]);
                let expected = significant
                    .iter()
                    .take(19)
                    .fold(0u64, |n, &c| n * 10 + u64::from(c - b'0'));
                assert_eq!((end, value, digits), (len, expected, significant.len()));
                // Every non-digit byte at every offset must stop the run, even inside an 8-byte word.
                if pattern == 2 {
                    for pos in 0..len {
                        for stop in [0, b'/', b':', b'.', b'e', 0x80, 0xff] {
                            let mut mutation = src.to_vec();
                            mutation[pos] = stop;
                            let actual = unsafe {
                                json_r3_test_digits(mutation.as_ptr(), len, &mut value, &mut digits)
                            };
                            assert_eq!(actual, pos);
                        }
                    }
                }
            }
        }
    }
}
fn compare(text: &[u8], valid: bool) {
    for alignment in [0, 1, 7, 31, 63] {
        let buf = padded(text, 0x3030_3030_3030_3030, alignment);
        let src = &buf[alignment..];
        let mut r3 = Engine::new(Arm::Stage2R3, 3, text.len());
        let mut reference = Engine::new(Arm::Rust, 3, text.len());
        assert_eq!(
            r3.run(src, text.len(), 0),
            valid,
            "R3: {}",
            String::from_utf8_lossy(text)
        );
        assert_eq!(reference.run(src, text.len(), 0), valid);
        if valid {
            assert_eq!(r3.projection(), reference.projection());
        }
    }
}
#[test]
fn truncation_and_exponent_edges() {
    for (s, significand, exponent, truncated) in [
        ("1234567890123456789.0", 1234567890123456789, 0, true),
        ("1234567890123456789e0", 1234567890123456789, 0, false),
        ("12345678901234567890e0", 1234567890123456789, 1, true),
        ("0.00000000000000000000123", 123, -23, false),
        ("1.25e+2", 125, 0, false),
        ("1.25e-2", 125, -4, false),
        ("1e-999999999", 1, -999999999, false),
        ("1e-1000000000", 1, -1000000000, false),
        ("1e-1000000001", 1, -1000000000, false),
        ("1e-999999999999999999999999999999", 1, -1000000000, false),
        ("0e999999999", 0, 999999999, false),
        ("0e1000000000", 0, 1000000000, false),
        ("0e1000000001", 0, 1000000000, false),
        ("-0e999999999999999999999999999999", 0, 1000000000, false),
        ("1e000000000000000000000001", 1, 1, false),
    ] {
        compare(s.as_bytes(), true);
        let buf = padded(s.as_bytes(), 0, 0);
        let mut e = Engine::new(Arm::Stage2R3, 3, s.len());
        assert!(e.run(&buf, s.len(), 1));
        assert!(e.run(&buf, s.len(), 4));
        let p = e.prototype.as_ref().unwrap();
        assert_eq!(p.nfloats, 1);
        let f = p.floats[0];
        assert_eq!(
            (f.significand, f.exponent, f.target_flags & 2 != 0),
            (significand, exponent, truncated),
            "{s}"
        );
        assert_eq!(f.span, (s.len() as u64) << 32);
    }
    for s in [
        "1e1000000000",
        "1e99999999999999999999999999",
        "1e+",
        "1e-",
        "1.",
        "01",
        "18446744073709551616",
        "-9223372036854775809",
    ] {
        compare(s.as_bytes(), false);
    }
}
#[test]
fn grouped_containers_empty_and_depth_limits() {
    for s in [
        "{}",
        "[]",
        "[{},[],{\"x\":[]}]",
        "{\"a\":1,\"b\":[],\"c\":{},\"a\":{\"x\":[1,2,3]}}",
        "[1,2,[3,4],5,6]",
    ] {
        compare(s.as_bytes(), true);
    }
    for s in [
        "[",
        "{",
        "[1,]",
        "[1,,2]",
        "{\"a\":1,}",
        "{\"a\" 1}",
        "{\"a\":[] \"b\":1}",
        "[{}{}]",
        "[[]]0",
    ] {
        compare(s.as_bytes(), false);
    }
    for depth in [1024, 1025] {
        for empty in [true, false] {
            let s = format!(
                "{}{}{}",
                "[".repeat(depth),
                if empty { "" } else { "0" },
                "]".repeat(depth)
            );
            compare(s.as_bytes(), depth == 1024);
            let s = format!(
                "{}{}{}",
                "{\"x\":".repeat(depth - 1),
                if empty { "{}" } else { "{\"x\":0}" },
                "}".repeat(depth - 1)
            );
            compare(s.as_bytes(), depth == 1024);
        }
    }
}
#[test]
fn r3_conversion_repeat_uses_immutable_descriptors() {
    let input = b"[1,-0e0,1.25,18446744073709551615,1.2345678901234567890123e-300]";
    let src = padded(input, u64::MAX, 0);
    let mut p = Engine::new(Arm::Stage2R3, 3, input.len());
    assert!(p.run(&src, input.len(), 0));
    let expected = p.projection();
    assert!(p.run(&src, input.len(), 1));
    assert!(p.run(&src, input.len(), 4));
    p.prepare_conversion_profile();
    for _ in 0..5 {
        assert!(p.run(&src, input.len(), 5));
        assert_eq!(p.projection(), expected);
    }
}
