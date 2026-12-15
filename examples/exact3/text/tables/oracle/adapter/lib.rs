#![no_std]

#[allow(unused_imports, dead_code)]
mod k {
    #[link(name = "tables", kind = "static")]
    unsafe extern "C" {}
    include!(concat!(env!("TMPDIR"), "/native/tables.rs"));
}

include!("types.rs");

pub fn line_break_class(ch: char) -> LineBreakClass {
    LINE_BREAK_VALUES[k::tt_line_break_class(ch as u32).unwrap() as usize]
}
pub fn east_asian_width(ch: char) -> EastAsianWidth {
    WIDTH_VALUES[k::tt_east_asian_width(ch as u32).unwrap() as usize]
}
pub fn is_extended_pictographic(ch: char) -> bool {
    k::tt_is_extended_pictographic(ch as u32).unwrap()
}
pub fn is_unassigned_cn(ch: char) -> bool {
    k::tt_is_unassigned_cn(ch as u32).unwrap()
}
pub fn is_pi_or_pf(ch: char) -> bool {
    k::tt_is_pi_or_pf(ch as u32).unwrap()
}
pub fn is_mn_or_mc(ch: char) -> bool {
    k::tt_is_mn_or_mc(ch as u32).unwrap()
}
pub fn indic_conjunct_break(ch: char) -> IndicConjunctBreak {
    INCB_VALUES[k::tt_indic_conjunct_break(ch as u32).unwrap() as usize]
}
pub fn bidi_class(ch: char) -> BidiClass {
    BIDI_VALUES[k::tt_bidi_class(ch as u32).unwrap() as usize]
}
pub fn bidi_bracket(ch: char) -> Option<(char, BidiBracketType)> {
    let packed = k::tt_bidi_bracket(ch as u32).unwrap();
    if packed == 0 {
        return None;
    }
    let kind = match packed & 3 {
        1 => BidiBracketType::Open,
        2 => BidiBracketType::Close,
        _ => unreachable!(),
    };
    Some((char::from_u32(packed >> 2).unwrap(), kind))
}
pub fn bidi_mirroring_glyph(ch: char) -> Option<char> {
    let value = k::tt_bidi_mirroring_glyph(ch as u32).unwrap();
    (value != 0).then(|| char::from_u32(value).unwrap())
}
pub fn grapheme_break_class(ch: char) -> GraphemeBreakClass {
    GRAPHEME_VALUES[k::tt_grapheme_break_class(ch as u32).unwrap() as usize]
}
pub fn script(ch: char) -> Script {
    SCRIPT_VALUES[k::tt_script(ch as u32).unwrap() as usize]
}
pub fn script_extensions(ch: char) -> &'static [Script] {
    let cp = ch as u32;
    let start = k::tt_script_extensions_start(cp).unwrap() as usize;
    let count = k::tt_script_extensions_len(cp).unwrap() as usize;
    let values = &SCRIPT_ROM[start..start + count];
    for (i, value) in values.iter().enumerate() {
        assert_eq!(*value as u32, k::tt_script_extension(cp, i as u32).unwrap());
    }
    values
}
pub fn total_table_bytes() -> usize {
    usize::try_from(k::tt_total_table_bytes().unwrap()).unwrap()
}
