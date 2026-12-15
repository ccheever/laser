
pub fn numeric(id: u16) -> bool {
    k::web_bindings_style(id.into(), false, false).unwrap() & 2 != 0
}
