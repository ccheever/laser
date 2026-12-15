include!("abi/glyph.rs");
const fn glyph(value: u16) -> u32 {
    match ffi::glyph_set_id(value as u32) {
        Ok(n) => n,
        Err(_) => panic!(),
    }
}
const BUILTIN: u32 = glyph(0);
