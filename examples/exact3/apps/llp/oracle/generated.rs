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
        count += 1;
    }
    count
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
        count += 1;
    }
    println!(
        "matched {count} generated LLP numbers and occurrence counts and {scalars} Unicode scalars"
    );
}
