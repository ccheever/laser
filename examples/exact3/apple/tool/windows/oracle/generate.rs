mod k {
    include!("abi/grammar.rs");
}
use std::hint::black_box;
fn main() {
    let mut seed = 0x176aa98c11335577u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let separators = [
        " ", ",", "\t", "\n", "\r", "\x0b", "\x0c", "\u{a0}", "\u{2003}", "", ",,,", "\0",
    ];
    let tokens = [
        "",
        "-1",
        "+0",
        "1e-400",
        "large",
        "medium",
        "fit-content",
        "bogus",
        "NaN",
        "Infinity",
        ".5",
        "10.",
        "1e+3",
        "1e-",
        "100.00000000000001",
        "0.01%",
        "1e309",
        "%",
        "-0.0",
        "+1.23",
        "1_2",
        "—",
    ];
    let mut dst = [0u8; 512];
    let mut words = [0u32; 128];
    let mut invalid = 0;
    let mut valid = 0;
    for i in 0..1_000_000 {
        let a = next();
        let b = next();
        let word = match a % 6 {
            0 => format!("{}.{}e{}", b % 101, next() % 10000, (a % 702) as i32 - 351),
            1 => format!("{}.{:02}%", b % 110, a % 100),
            2 => format!("{}{}", b, if a & 16 == 0 { "%" } else { "" }),
            _ => tokens[(b % tokens.len() as u64) as usize].to_owned(),
        };
        let mut raw = String::new();
        for _ in 0..next() % 6 {
            raw.push_str(separators[next() as usize % separators.len()]);
            raw.push_str(tokens[next() as usize % tokens.len()]);
        }
        raw.push_str(&word);
        raw.push_str(separators[next() as usize % separators.len()]);
        let mut data = raw.as_bytes().to_vec();
        if a % 19 == 0 {
            data.push(128 + (b % 128) as u8);
        }
        let n = k::at_route_detent_specs(&[data.len() as u32], &data, &mut words).unwrap();
        if let Ok(s) = std::str::from_utf8(&data) {
            let parts: Vec<_> = s
                .trim()
                .split(|c: char| c == ',' || c.is_ascii_whitespace())
                .filter(|s| !s.is_empty())
                .collect();
            assert_eq!(
                n,
                if parts.is_empty() {
                    0
                } else {
                    2 + 2 * parts.len() as i64
                },
                "{i}: {s:?}"
            );
            if n > 0 {
                assert_eq!(&words[..2], &[1, parts.len() as u32]);
                for (j, v) in parts.iter().enumerate() {
                    let start = words[2 + 2 * j] as usize;
                    assert_eq!(
                        &s[start..start + words[3 + 2 * j] as usize],
                        *v,
                        "{i}: {s:?}"
                    );
                }
            }
        } else {
            assert_eq!(n, -9223372036854775807);
            invalid += 1;
        }
        let route = black_box(b as u32);
        let index = a as u32;
        let expected = swift_detent_expr(&word, route, index as usize).unwrap_or_default();
        let n = k::window_expression(word.as_bytes(), route, index, &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], expected.as_bytes(), "{i}: {word:?}");
        if n > 0 {
            valid += 1;
        }
    }
    println!("1000000 {invalid} {valid}");
}
