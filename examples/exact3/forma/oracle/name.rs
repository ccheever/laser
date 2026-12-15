//! Read the corpus as the public Rust parser does. Keep invalid spellings too.
use exact_forma::{is_name, parse};
use std::{collections::BTreeSet, fs, path::Path};

fn main() {
    let mut names = BTreeSet::new();
    for folder in ["tests/corpus", "tests/fmt"] {
        for source in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)).unwrap() {
            let path = source.unwrap().path();
            if !path.extension().is_some_and(|s| s == "forma") {
                continue;
            }
            let src = fs::read_to_string(path).unwrap();
            if let Ok(d) = parse(&src) {
                for token in d.tokens.into_iter().chain(d.icons).chain(d.params) {
                    names.insert(token.name.value);
                }
                for at in d.exports.unwrap_or_default() {
                    names.insert(at.value);
                }
            }
            for line in src.lines() {
                if let Some((lhs, _)) = line.split_once('=') {
                    names.insert(lhs.trim().into());
                }
            }
        }
    }
    for s in ["", "x", ".", "a.b", "..", "a..b", "-x", "a.-x", "a.1", "_", "a.",
              "é", "x.ß", "A-b_0", "A._", "x\0", "x\ny", "a--b", "0", ".A"] {
        names.insert(s.into());
    }
    let mut state = 1121u32;
    let alphabet = b"aZ0-_.x97 /";
    for n in 0..256 {
        let mut s = String::new();
        for _ in 0..n % 28 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(alphabet[state as usize % alphabet.len()] as char);
        }
        names.insert(s);
    }
    for s in names {
        print!("{:02x}", is_name(&s) as u8);
        for b in s.bytes() {
            print!("{b:02x}");
        }
        println!();
    }
}
