pub fn font_index(family: u16, slant: u8) -> u32 {
    face_font_id(exact_core::style_ir::TextFace {family, slant, numeric: 0}, 16.).0
}
