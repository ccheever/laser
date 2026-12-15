//! Harvest Unicode fixtures, boundary cases, and the browser corpus from the pin.
mod breaks;
use exact_text::grapheme::{boundaries, GraphemeState};
use std::{env, fs, path::PathBuf};

fn word(dst: &mut Vec<u8>, n: usize) {
    dst.extend(u32::try_from(n).unwrap().to_le_bytes());
}

fn segmentation(text: &str, dst: &mut Vec<u8>) {
    let offsets = boundaries(text);
    word(dst, text.len());
    word(dst, offsets.len());
    dst.extend(text.as_bytes());
    for offset in &offsets {
        word(dst, *offset);
    }
    let mut state = GraphemeState::default();
    let mut splits = vec![];
    for (i, ch) in text.char_indices() {
        let split = state.advance(ch);
        dst.push(split as u8);
        if split {
            splits.push(i);
        }
    }
    splits.push(text.len());
    assert_eq!(offsets, splits);
}

fn fixtures(name: &str) -> Vec<String> {
    let tests = PathBuf::from(env::var_os("RUST_TREE").unwrap()).join("text/engine/tests");
    let file = fs::read_to_string(tests.join(format!("ucd/{name}Test.txt"))).unwrap();
    file.lines()
        .map(|s| s.split('#').next().unwrap().trim())
        .filter(|s| !s.is_empty())
        .map(|row| {
            row.split_whitespace()
                .filter(|s| !matches!(*s, "×" | "÷"))
                .map(|s| char::from_u32(u32::from_str_radix(s, 16).unwrap()).unwrap())
                .collect()
        })
        .collect()
}

fn random_cases(alphabet: &str, count: usize) -> Vec<String> {
    let mut state = 0x18c0_ffee_u32;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize
    };
    let choices: Vec<_> = alphabet.chars().collect();
    (0..count)
        .map(|i| {
            (0..i % 33)
                .map(|_| {
                    if random() % 4 == 0 {
                        char::from_u32((random() % 0x110000) as u32).unwrap_or('x')
                    } else {
                        choices[random() % choices.len()]
                    }
                })
                .collect()
        })
        .collect()
}

#[cfg(generated)]
mod generated;
#[cfg(generated)]
fn main() {
    generated::compare();
}

#[cfg(not(generated))]
fn main() {
    let mut rows = fixtures("GraphemeBreak");
    assert_eq!(rows.len(), 10);
    // Both in-file Rust tests, including every printable ASCII scalar.
    rows.push("x".repeat(255) + "\r\n\r\t\n\r\n");
    rows.extend((0x20_u8..=0x7e).map(|c| char::from(c).to_string()));
    rows.extend(
        [
            "",
            "\0",
            "\r",
            "\r\n",
            "\n\r",
            "a\u{301}",
            "\u{600}x",
            "👩🏻‍🚀",
            "🇨🇦🇺🇸🇲",
            "क्क",
            "क्\u{301}क",
            "각",
            "각ᆨ",
            "\u{10ffff}",
            "ᄀᄀ가",
            "ᄀ각",
            "ᅡᅡ",
            "각ᆨ",
            "👩‍a",
            "\u{600}\r",
            "aा",
        ]
        .into_iter()
        .map(String::from),
    );
    for n in [254, 255, 256, 257, 511, 512, 513] {
        rows.push("a".repeat(n) + "\r\n");
        rows.push("🇵".repeat(n) + "🇹");
    }
    rows.extend(random_cases("a\0\t\r\n\u{600}각가각\u{301}👩🏽‍🚀🇧🇷क्ा", 256));
    let mut data = vec![];
    for row in &rows {
        segmentation(row, &mut data);
    }
    fs::write("grapheme.bin", &data).unwrap();
    println!("grapheme {}", rows.len());

    let corpus =
        PathBuf::from(env::var_os("RUST_TREE").unwrap()).join("text/engine/tests/breaks.txt");
    let corpus = fs::read_to_string(corpus).unwrap();
    let texts: Vec<_> = corpus
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with(['#', '@', '=']))
        .collect();
    let mut data = vec![];
    for s in &texts {
        segmentation(s, &mut data);
    }
    fs::write("corpus.bin", &data).unwrap();
    println!("corpus {}", texts.len());
    breaks::harvest(&texts);
}
