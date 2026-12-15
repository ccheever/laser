impl SafeArea {
    fn bits(text: &str) -> Option<u8> {
        u8::try_from(laser_style::ks_generated_safe_area_bits(text.as_bytes()).unwrap()).ok()
    }
}
