impl LineHeight {
    fn k_height(self) -> (u32, u32) {
        match self {
            Self::Normal => (0, 0),
            Self::Number(n) => (1, n.to_bits()),
            Self::Length(n) => (2, n.to_bits()),
        }
    }
    fn k_info(self, font: f32) -> u64 {
        let (tag, bits) = self.k_height();
        laser_style::ks_rows_height(tag, bits, font).unwrap()
    }
    pub fn resolve(self, font_size: f32) -> Option<f32> {
        let info = self.k_info(font_size);
        (info >> 34 != 0).then(|| f32::from_bits(info as u32))
    }
    pub fn is_finite(self) -> bool {
        self.k_info(0.) >> 32 & 1 != 0
    }
    pub fn is_valid(self) -> bool {
        self.k_info(0.) >> 33 & 1 != 0
    }
    pub fn css(self) -> String {
        let (tag, bits) = self.k_height();
        let v=laser_style::KsLineHeight{tag,valueBits:bits};
        let mut dst=[0;192];
        let n=laser_style::ks_rows_line_css(&v,&mut dst).unwrap();
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()
    }
}
fn k_value<'a>(v: &'a StyleValue<'_>) -> (u32, f64, &'a [u8]) {
    match v {
        StyleValue::Number(n) => (0, *n, &[]),
        StyleValue::Text(t) => (1, 0., t.as_bytes()),
        StyleValue::Percent(n) => (2, *n, &[]),
        StyleValue::Auto => (3, 0., &[]),
        StyleValue::Vec2(..) => (4, 0., &[]),
    }
}
