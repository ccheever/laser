#![allow(dead_code)]
mod k {
    include!(env!("APP_BINDINGS"));
}
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> usize {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as usize
    }
    fn text(&mut self, parts: &[&str]) -> String {
        let mut s = String::new();
        for _ in 0..self.next() % 9 {
            s.push_str(parts[self.next() % parts.len()]);
        }
        s
    }
}
use llp_terminal::corpus::{count_ci, parse_llp_number};
fn unicode() -> usize {
    let mut count = 0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let cp = u32::from(ch);
        assert_eq!(
            k::base_whitespace(cp).unwrap(),
            ch.is_whitespace(),
            "U+{cp:04X}"
        );
        let mut src = [0; 4];
        let mut dst = [0; 16];
        let input = ch.encode_utf8(&mut src).as_bytes();
        for (upper, expected) in [
            (false, ch.to_lowercase().collect::<String>()),
            (true, ch.to_uppercase().collect::<String>()),
        ] {
            let n = k::base_case(input, upper, &mut dst).unwrap();
            assert_eq!(
                &dst[..usize::try_from(n).unwrap()],
                expected.as_bytes(),
                "U+{cp:04X} upper={upper}"
            );
        }
        count += 1;
    }
    count
}
include!(env!("META_ORACLE"));
use exact_plan::Value;
include!("adapter/wire.rs");

fn entry(rng: &mut Rng, i: usize, prefix: &str) {
    let name = match i % 7 {
        0 => "AGENTS.md".to_string(),
        1 => "a.md.md".to_string(),
        2 => "x.MD".to_string(),
        3 => "12.007-slug.md".to_string(),
        _ => format!("{prefix}-x.md"),
    };
    let mut body = "\n".repeat([0, 1, 18, 19, 20, 21][rng.next() % 6]);
    body.push_str(&rng.text(&[
        "# A\n",
        "# Z",
        "**Type:** Doc\r\n",
        "**Status:** A\n",
        "**Status:** B",
        "## X",
        "\u{3000}",
        "\n",
        "\0",
        "λ",
        " ",
        "\r",
        "\r\n",
        "**Type:** ",
        "# ",
    ]));
    let mut b = [0; 2048];
    let mut keys = [0; 256];
    let n = k::llp_entry(name.as_bytes(), body.as_bytes(), &mut keys, &mut b).unwrap();
    if !name.ends_with(".md") || name.eq_ignore_ascii_case("AGENTS.md") {
        assert_eq!(n, 0, "seed 42 case {i} {name:?} {body:?}");
        return;
    }
    let (number, sk) = parse_llp_number(&name);
    let id = if number.is_empty() {
        name.trim_end_matches(".md").to_string()
    } else {
        number.replace('.', "-")
    };
    let (mut title, kind, status) = extract_header_meta(&body);
    if title.is_empty() {
        title = name.clone();
    }
    let expected = Value::record(vec![
        Value::str(&id),
        Value::str(&number),
        Value::Number(sk.len() as f64),
        Value::Number(sk.len().saturating_sub(1) as f64),
        Value::str(&title),
        Value::str(&title.to_ascii_lowercase()),
        Value::str(&kind),
        Value::str(&status),
        Value::str(&body.to_ascii_lowercase()),
    ]);
    let mut bytes = vec![];
    encode(&expected, &mut bytes);
    assert_eq!(
        bytes,
        &b[..n as usize],
        "seed 42 case {i} {name:?} {body:?}"
    );
    assert_eq!(sk, &keys[..sk.len()], "seed 42 case {i} {name:?} {body:?}");
}

fn order() {
    for n in [0u32, 1, 2, 3, 4, 5, 17, 257, 2000, 5000, 10000, 20000] {
        for reverse in [true, false] {
            let mut rows = Vec::new();
            let mut keys = Vec::new();
            for i in 0..n {
                rows.extend([i, 1, 0, 0]);
                keys.push(if reverse {
                    n - i
                } else {
                    i.wrapping_mul(1234567) % 137
                });
            }
            let mut actual = vec![0; n as usize];
            let mut expected: Vec<_> = (0..n).collect();
            let start = std::time::Instant::now();
            expected.sort_by_key(|i| keys[*i as usize]);
            let rust_ns = start.elapsed().as_nanos();
            let start = std::time::Instant::now();
            assert!(k::llp_order(&rows, &keys, b"", &mut actual).unwrap());
            let ns = start.elapsed().as_nanos();
            assert_eq!(actual, expected, "order {n} reverse={reverse}");
            if reverse && n >= 2000 {
                println!("reverse {n} in {ns} ns, Rust sort_by_key {rust_ns} ns");
            }
        }
    }
}
fn main() {
    let scalars = unicode();
    let mut rng = Rng(42);
    let mut count = 0;
    let mut keys = [0; 256];
    for i in 0..1_000_000 {
        let s = rng.text(&[
            "0",
            "9",
            "007",
            "12",
            "4294967295",
            "4294967296",
            ".",
            "..",
            "-x",
            "-",
            ".md",
            "A",
            "a",
            "é",
            "\0",
            "\n",
            "",
        ]);
        let (prefix, nums) = parse_llp_number(&s);
        let n = k::llp_number(s.as_bytes(), &mut keys).unwrap();
        assert_eq!(prefix.len(), (n >> 32) as usize, "seed 42 case {i} {s:?}");
        assert_eq!(
            nums,
            &keys[..u32::try_from(n & 0xffffffff).unwrap() as usize],
            "seed 42 case {i} {s:?}"
        );
        let q = ["", "0", "00", "1", "A", "é", "\0", "-", ".", "9", "\n"][rng.next() % 11];
        assert_eq!(
            count_ci(&s, q),
            k::llp_count(s.as_bytes(), q.as_bytes()).unwrap() as usize,
            "seed 42 case {i} {s:?} {q:?}"
        );
        entry(&mut rng, i, &s);
        count += 1;
    }
    println!(
        "matched {count} generated LLP numbers, occurrence counts and entries and {scalars} Unicode scalars"
    );
    order();
}
