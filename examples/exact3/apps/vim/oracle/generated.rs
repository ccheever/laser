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
use exact_vim::buffer::Buffer;
fn main() {
    let mut rng = Rng(42);
    let mut count = 0;
    let mut m = [0; 2576];
    let mut d = [0; 256];
    for i in 0..1_000_000 {
        let s = rng.text(&[
            "a", "\r", "\n", "\r\n", "\x01", "\0", "\t", "é", "界", "λ", "😀", "a\n\nb", "",
        ]);
        let expected = Buffer::from_text(&s, None);
        assert!(
            k::vim_load(s.as_bytes(), &mut m, &mut d).unwrap(),
            "seed 42 case {i} {s:?}"
        );
        let mut p = 0;
        for line in &expected.lines {
            let end = p + line.len();
            assert_eq!(line.as_bytes(), &d[p..end], "seed 42 case {i} {s:?}");
            assert_eq!(d[end], 255, "seed 42 case {i} {s:?}");
            p = end + 1;
        }
        assert_eq!(
            (p, expected.lines.len()),
            (m[0] as usize, m[1] as usize),
            "seed 42 case {i} {s:?}"
        );
        count += 1;
    }
    for byte in 0..=255u8 {
        assert_eq!(k::vim_load(&[byte], &mut m, &mut d).unwrap(), byte < 128);
    }
    println!("matched {count} generated Vim documents");
}
