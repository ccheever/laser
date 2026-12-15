// Offline provenance for the static UTS 46 and canonical composition tables.
// Emit data only. No grants code or URLs are called to produce these rows.
use icu_normalizer::{
    properties::{
        CanonicalCombiningClassMap, CanonicalComposition, CanonicalDecomposition, Decomposed,
    },
    DecomposingNormalizer,
};
use idna_adapter::*;
use std::collections::BTreeMap;
fn blob(name: &str, words: Vec<u32>) {
    eprintln!("{name}: {} words", words.len());
    print!("const gr_{name}: Slice[u8]=b\"");
    for word in words {
        for b in word.to_le_bytes() {
            print!("\\x{b:02x}");
        }
    }
    println!("\"");
}
fn main() {
    let a = Adapter::new();
    let nfd = DecomposingNormalizer::new_nfd();
    let ccc = CanonicalCombiningClassMap::new();
    let decomp = CanonicalDecomposition::new();
    let compose = CanonicalComposition::new();
    let mut index = Vec::new();
    let mut payload = Vec::new();
    let mut pairs = BTreeMap::new();
    let mut prev = None;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let cp = c as u32;
        let hangul = (0xac00..0xd7a4).contains(&cp);
        if !hangul {
            if let Decomposed::Expansion(x, y) = decomp.decompose(c) {
                if compose.compose(x, y) == Some(c) {
                    pairs.insert((x as u32, y as u32), cp);
                }
            }
        }
        let mapped: Vec<_> = a.map_normalize(std::iter::once(c)).collect();
        let offset = if mapped == ['\u{fffd}'] {
            1
        } else if mapped.is_empty() {
            2
        } else if hangul {
            0
        } else {
            let seq: Vec<_> = nfd.normalize_iter(mapped.into_iter()).collect();
            if seq == [c] {
                0
            } else {
                let pos = payload.len() as u32 + 3;
                payload.push(seq.len() as u32);
                payload.extend(seq.iter().map(|&x| x as u32));
                pos
            }
        };
        let bc = a.bidi_class(c);
        let jt = a.joining_type(c);
        let bits = [
            a.is_mark(c),
            a.is_virama(c),
            jt.is_transparent(),
            jt.to_mask().intersects(LEFT_OR_DUAL_JOINING_MASK),
            jt.to_mask().intersects(RIGHT_OR_DUAL_JOINING_MASK),
            bc.to_mask().intersects(RTL_MASK),
            bc.is_ltr(),
            bc.is_nonspacing_mark(),
            bc.is_european_number(),
            bc.is_arabic_number(),
            bc.to_mask().intersects(FIRST_BC_MASK),
            bc.to_mask().intersects(LAST_LTR_MASK),
            bc.to_mask().intersects(LAST_RTL_MASK),
            bc.to_mask().intersects(MIDDLE_LTR_MASK),
            bc.to_mask().intersects(MIDDLE_RTL_MASK),
            a.normalize_validate(std::iter::once(c))
                .ne(std::iter::once(c)),
        ];
        let flags = bits
            .into_iter()
            .enumerate()
            .fold(ccc.get_u8(c) as u32, |v, (i, b)| {
                v | ((b as u32) << (8 + i))
            });
        if prev != Some((offset, flags)) {
            index.extend([cp, offset, flags]);
            prev = Some((offset, flags));
        }
    }
    println!("// ICU4X 2.4.0 and idna_adapter 1.2.2 data. See oracle/unicode.inc.");
    blob("UCD", index);
    blob("EXPANSION", payload);
    blob(
        "COMPOSE",
        pairs
            .into_iter()
            .flat_map(|((a, b), c)| [a, b, c])
            .collect(),
    );
}
