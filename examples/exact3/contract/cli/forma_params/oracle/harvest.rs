use contract::{forma_levels::bare, forma_uses::names};
use std::io::{self, BufRead};

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn pair(text: &str, name: &str) {
    println!(
        "word\t{}\t{}\t{}\t{}",
        hex(text),
        hex(name),
        bare(text) as u8,
        names(text, name) as u8
    );
}

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let (text, name) = line.split_once('\t').unwrap();
        pair(text, name);
    }
    for c in 0..=127u8 {
        let c = char::from(c);
        for text in [format!("{c}a"), format!("a{c}"), format!("z{c}a{c}")] {
            pair(&text, "a")
        }
    }
    let mut seed = 21211u32;
    for i in 0..256 {
        let mut text = String::new();
        for _ in 0..i % 18 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            text.push(['.', '#', 'a', 'a', 'a', '1', '-', 'é', ' ', '🎈'][seed as usize % 10]);
        }
        pair(&text, ["", "a", "aa", "é", "🎈", "a."][i % 6])
    }
}
