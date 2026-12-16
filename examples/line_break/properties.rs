use exact_text_tables::{
    EastAsianWidth as Width, east_asian_width, is_extended_pictographic, is_pi_or_pf,
    is_unassigned_cn,
};
use std::collections::BTreeMap;

fn flags(ch: char) -> u8 {
    let east = matches!(east_asian_width(ch), Width::W | Width::F | Width::H);
    let quote = is_pi_or_pf(ch);
    let open = quote
        && matches!(
            ch,
            '«' | '‘'
                | '‛'
                | '“'
                | '‟'
                | '‹'
                | '\u{2e02}'
                | '\u{2e04}'
                | '\u{2e09}'
                | '\u{2e0c}'
                | '\u{2e1c}'
                | '\u{2e20}'
        );
    let pict = is_unassigned_cn(ch) && is_extended_pictographic(ch);
    let v = east as u8
        | ((open as u8) << 1)
        | (((quote && !open) as u8) << 2)
        | (((ch == '◌') as u8) << 3)
        | ((pict as u8) << 4);
    assert!(!ch.is_ascii() || v == 0);
    v
}

// @ref LLP 0038#walking-cluster-boundaries — class in bits 0..5.
// Bit 6 selects CJK scripts. Bit 7 means a mark for SA, wide for PO.
fn classes_table() -> Vec<u8> {
    use exact_text_tables::{
        LineBreakClass::{PO, SA},
        Script, is_mn_or_mc, line_break_class, script,
    };
    let mut pages = std::collections::BTreeMap::new();
    let mut directory = Vec::new();
    let mut table = Vec::new();
    for start in (0..0x110000).step_by(256) {
        let block: [u8; 256] = std::array::from_fn(|i| {
            char::from_u32(start + i as u32).map_or(0, |c| {
                let class = line_break_class(c);
                let code = class as u8 + 1;
                assert!(code < 64);
                let cjk = matches!(script(c), Script::Han | Script::Hiragana | Script::Katakana);
                let contextual = match class {
                    SA => is_mn_or_mc(c),
                    PO => matches!(east_asian_width(c), Width::A | Width::W | Width::F),
                    _ => false,
                };
                code | ((cjk as u8) << 6) | ((contextual as u8) << 7)
            })
        });
        let page = pages.entry(block).or_insert_with(|| {
            let index = table.len() / 256;
            table.extend_from_slice(&block);
            index
        });
        directory.push(*page);
    }
    let mut bytes = directory
        .into_iter()
        .map(|x| u8::try_from(x).unwrap())
        .collect::<Vec<_>>();
    bytes.extend_from_slice(&table);
    bytes
}

fn main() {
    let mut directory = Vec::new();
    let mut pages = BTreeMap::new();
    let mut blocks = Vec::new();
    for base in (0..0x110000).step_by(256) {
        let page: [u8; 256] =
            std::array::from_fn(|i| char::from_u32(base + i as u32).map_or(0, flags));
        directory.push(*pages.entry(page).or_insert_with(|| {
            let n = u8::try_from(blocks.len() / 256).unwrap();
            blocks.extend_from_slice(&page);
            n
        }));
    }
    assert_eq!(directory.len(), 4352);
    directory.extend_from_slice(&blocks);
    println!("{} pages, {} bytes", pages.len(), directory.len());
    let classes = classes_table();
    println!("{} class bytes", classes.len());
    let mut args = std::env::args_os().skip(1);
    let properties = args.next().expect("property path");
    let codes = args.next().expect("class path");
    assert_ne!(properties, codes);
    std::fs::write(properties, directory).unwrap();
    std::fs::write(codes, classes).unwrap();
}
