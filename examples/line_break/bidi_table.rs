// @ref LLP 0038#left-to-right-paragraphs — class plus one or a pair
// number. Pair identities use the canonical closing character.
use exact_text_tables::{BidiBracketType, BidiClass, bidi_bracket, bidi_class};
use std::collections::BTreeMap;

fn main() {
    assert_eq!(exact_text_tables::UNICODE_VERSION, "18.0.0");
    let mut pairs = BTreeMap::new();
    let mut pages = BTreeMap::new();
    let mut table = Vec::new();
    let mut data = Vec::new();
    for first in (0..0x110000).step_by(256) {
        let page: [u8; 256] = std::array::from_fn(|i| {
            let Some(c) = char::from_u32(first + i as u32) else {
                return 0;
            };
            let class = bidi_class(c);
            let Some((partner, kind)) = bidi_bracket(c) else {
                return class as u8 + 1;
            };
            assert_eq!(class, BidiClass::ON);
            let (close, bit) = match kind {
                BidiBracketType::Open => (partner, 0),
                BidiBracketType::Close => (c, 1),
            };
            let key = if close == '\u{232a}' { '〉' } else { close };
            let next = u8::try_from(32 + 2 * pairs.len()).unwrap();
            *pairs.entry(key).or_insert(next) | bit
        });
        let index = pages.entry(page).or_insert_with(|| {
            let id = u8::try_from(data.len() / 256).unwrap();
            data.extend_from_slice(&page);
            id
        });
        table.push(*index);
    }
    assert_eq!(table.len(), 4352);
    assert_eq!(table[0], 0);
    table.extend_from_slice(&data);
    println!(
        "{} keys, {} pages, {} bytes",
        pairs.len(),
        pages.len(),
        table.len()
    );
    std::fs::write(std::env::args_os().nth(1).unwrap(), table).unwrap();
}
