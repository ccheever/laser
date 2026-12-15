/// Is this an admitted unit?
pub fn is_known_unit(word: &str) -> bool {
    syntax_ffi::cs_is_known_unit(word.as_bytes()).unwrap()
}
/// Resolve the K unit ID into the generated table.
pub fn known_unit_static(word: &str) -> Option<&'static str> {
    KNOWN_UNITS
        .get(syntax_ffi::cs_known_unit_static(word.as_bytes()).unwrap() as usize)
        .copied()
}
/// Is this a declaration keyword?
pub fn is_top_level_keyword(word: &str) -> bool {
    syntax_ffi::cs_is_top_level_keyword(word.as_bytes()).unwrap()
}
pub(crate) fn punct(value: &str) -> &'static str {
    if value == "#" {
        return "#";
    }
    OPERATORS.iter().copied().find(|&s| s == value).unwrap()
}
