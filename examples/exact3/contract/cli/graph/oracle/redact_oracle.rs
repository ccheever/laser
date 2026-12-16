#[allow(dead_code)]
#[path = "abi/redact.rs"]
mod k;
use std::path::Path;
fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = 39512851u32;
    let mut rand = |m: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % m
    };
    let pieces = [
        "", "a", "aa", "a", "é", "e\u{301}", "\n", "😀", "./a", "\r\n", "\0", "中", "p/a", "\"",
    ];
    let mut seen = 0;
    for i in 0..n {
        let pattern = pieces[rand(pieces.len())];
        let dir = Path::new(pattern);
        let public = pieces[rand(pieces.len())].to_owned();
        let mut input = Vec::new();
        for _ in 0..rand(9) {
            input.extend_from_slice(pieces[rand(pieces.len())].as_bytes());
        }
        if i % 3 == 0 {
            input.push((i / 3) as u8)
        }
        if i % 5 == 0 {
            input.extend_from_slice(pattern.as_bytes())
        }
        let mut out = [0u8; 512];
        let call = |out: &mut [u8]| {
            k::cli_graph_redact(&input, pattern.as_bytes(), public.as_bytes(), 0, out).unwrap()
        };
        if let Ok(message) = std::str::from_utf8(&input) {
            let expected = include!("redact_pin.in");
            assert_eq!(
                call(&mut out[..i % 8]),
                expected.len() as i64,
                "short case {i} {input:?} {pattern:?} {public:?}"
            );
            assert_eq!(
                call(&mut out),
                expected.len() as i64,
                "case {i} {input:?} {pattern:?} {public:?}"
            );
            assert_eq!(
                &out[..expected.len()],
                expected.as_bytes(),
                "case {i} {input:?} {pattern:?} {public:?}"
            );
        } else {
            assert_eq!(call(&mut out), -2, "invalid input {i} {input:?}")
        }
        seen += 1;
    }
    let big = vec![b'a'; 65536];
    let mut edge = [0; 2];
    assert_eq!(
        k::cli_graph_redact(&big, b"a", &big, 4294967295, &mut edge).unwrap(),
        4294967296
    );
    assert_eq!(edge, [b'a', 0]);
    assert_eq!(
        k::cli_graph_redact(&big, b"a", &big, u64::MAX, &mut edge).unwrap(),
        4294967296
    );
    println!("{{\"redact\":{seen}}}");
}
