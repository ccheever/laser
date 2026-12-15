use std::borrow::Cow;
use std::io::Write;
use exact_text::whitespace;
use exact_layout::WhiteSpace::*;

fn collapse_normal(input: &str) -> Cow<'_, str> {
    let got = whitespace::collapse_normal(input);
    let mut f = std::fs::OpenOptions::new().append(true).open("normal.bin").unwrap();
    f.write_all(&(input.len() as u32).to_le_bytes()).unwrap();
    f.write_all(&(got.len() as u32).to_le_bytes()).unwrap();
    f.write_all(&[matches!(got, Cow::Borrowed(_)) as u8]).unwrap();
    f.write_all(input.as_bytes()).unwrap();
    f.write_all(got.as_bytes()).unwrap();
    got
}

fn main() {
    std::fs::File::create("normal.bin").unwrap();
    fast_path_borrows_already_normalized_strings();
    collapses_whitespace_breaks_zwsp_bidi_and_preserves_non_ascii_spaces();
    for input in [" a", "a ", "a  b", "a\tb", "a\nb", " a\u{200e}b", "a \u{200e} b", "a\u{2069} b", "a\rb", "a\r\u{200b}"] {
        let _ = collapse_normal(input);
    }
    let alphabet = ['a','\t',' ','\n','\r','文','🦀','\u{200b}','\u{61c}','\u{200e}','\u{200f}',
        '\u{2029}','\u{202a}','\u{202e}','\u{202f}','\u{2065}','\u{2066}','\u{2069}','\u{206a}'];
    let mut seed = 0xcafe9951u32;
    for n in 0..144 {
        let mut s = String::new();
        for _ in 0..n%26 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(alphabet[seed as usize % alphabet.len()]);
        }
        let _ = collapse_normal(&s);
    }
    let mut modes=Vec::new();
    for m in [Normal, Nowrap, Pre, PreWrap, PreLine, BreakSpaces] {
        modes.extend([whitespace::collapses(m) as u8, whitespace::wraps(m) as u8,
                      whitespace::phase_two(m) as u8]);
    }
    std::fs::write("modes.bin", modes).unwrap();
}
