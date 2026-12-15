include!("abi/origin.rs");
fn main() {
    let mut seed = 0xc018_9151u32;
    let mut invalid = 0;
    let mut n = 0;
    let corpus: &[&[u8]] = &[
        b"",
        b"/",
        b"/detail",
        b"TrUe",
        b"Password",
        b"MARKDOWN",
        b"log",
        b"blog",
        b"menu log",
        b"log\nstatus",
        b"\x0blog",
        b"\xff",
        b"\x00",
        b"\xed\xa0\x80",
        "🍂".as_bytes(),
    ];
    let mut input = Vec::new();
    for i in 0..1_000_000 {
        input.clear();
        for _ in 0..=i % 4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            input.extend_from_slice(corpus[seed as usize % corpus.len()]);
        }
        if seed & 8 == 0 {
            input.push((seed >> 17) as u8);
        }
        if i % 127 == 0 {
            input.extend(0u8..=255);
        }
        let (url, word) = match std::str::from_utf8(&input) {
            Err(_) => {
                invalid += 1;
                (0, 255)
            }
            Ok(s) => {
                let url = match s {
                    "" => 1,
                    "/" => 2,
                    _ => 3,
                };
                let word = if s.eq_ignore_ascii_case("password") {
                    1
                } else if s.eq_ignore_ascii_case("true") {
                    2
                } else if s.eq_ignore_ascii_case("markdown") {
                    3
                } else if s.split_ascii_whitespace().any(|w| w == "log") {
                    4
                } else {
                    0
                };
                (url, word)
            }
        };
        assert_eq!(
            (
                ce_origin_url(&input).unwrap(),
                ce_origin_keyword(&input).unwrap()
            ),
            (url, word),
            "{input:?}"
        );
        n += 1;
    }
    println!("{n} {invalid}");
}
