// @ref LLP 0036.001#private-literal — generate one closed kernel from
// Exact3's pinned property API. No runtime paths or writable tables.
use exact_text_tables::{
    GraphemeBreakClass as G, IndicConjunctBreak as I, grapheme_break_class, indic_conjunct_break,
    is_extended_pictographic,
};
use std::{collections::BTreeMap, fmt::Write, path::PathBuf};

fn main() {
    assert_eq!(exact_text_tables::UNICODE_VERSION, "18.0.0");
    let out = PathBuf::from(std::env::args_os().nth(1).expect("new directory"));
    let mut source = String::new();
    for (name, class) in [
        ("CONTROL", G::Control),
        ("CR", G::CR),
        ("EXTEND", G::Extend),
        ("L", G::L),
        ("LF", G::LF),
        ("LV", G::LV),
        ("LVT", G::LVT),
        ("PREPEND", G::Prepend),
        ("RI", G::RegionalIndicator),
        ("SPACING", G::SpacingMark),
        ("T", G::T),
        ("V", G::V),
        ("ZWJ", G::ZWJ),
    ] {
        writeln!(source, "const {name}: u32={}", class as u8).unwrap();
    }
    for (name, class) in [
        ("CONSONANT", I::Consonant),
        ("LINKER", I::Linker),
        ("INDIC_EXTEND", I::Extend),
    ] {
        writeln!(source, "const {name}: u32={}", class as u8).unwrap();
    }

    let mut directory = vec![];
    let mut pages = BTreeMap::new();
    let mut data = vec![];
    for base in (0..0x110000).step_by(256) {
        let page: [u8; 256] = std::array::from_fn(|i| {
            let Some(c) = char::from_u32(base + i as u32) else {
                return 0;
            };
            let g = grapheme_break_class(c);
            let indic = indic_conjunct_break(c);
            let pict = is_extended_pictographic(c);
            // Both ASCII loops assume only CR followed by LF can join.
            // A whole ASCII chunk must clear linker and pictograph history.
            if c.is_ascii() {
                assert_eq!(
                    g,
                    match c {
                        '\r' => G::CR,
                        '\n' => G::LF,
                        c if c.is_ascii_control() => G::Control,
                        _ => G::Other,
                    }
                );
                assert_eq!(indic, I::None);
                assert!(!pict);
            }
            assert!((g as u8) < 31 && (indic as u8) < 4);
            (g as u8) | ((indic as u8) << 5) | ((pict as u8) << 7)
        });
        directory.push(*pages.entry(page).or_insert_with(|| {
            let id = u8::try_from(data.len() / 256).unwrap();
            data.extend_from_slice(&page);
            id
        }));
    }
    assert!(directory.iter().all(|&p| usize::from(p) < pages.len()));
    writeln!(source, "const DIRECTORY: u32={}", directory.len()).unwrap();
    source.push_str("const TABLE: Slice[u8]=b\"");
    for b in directory.iter().chain(&data) {
        write!(source, "\\x{b:02x}").unwrap();
    }
    source.push_str("\"\n");
    source.push_str(include_str!("kernel.lsrk.in"));
    std::fs::create_dir(&out).unwrap();
    std::fs::write(out.join("kernel.lsrk"), source).unwrap();
    std::fs::write(out.join("main.ts"), include_str!("main.ts")).unwrap();
    std::fs::write(out.join("app.lsrk"), include_str!("app.lsrk")).unwrap();
}
