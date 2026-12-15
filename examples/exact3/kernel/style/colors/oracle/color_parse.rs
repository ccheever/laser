use super::Color;
use laser_style as k;
impl Color {
    pub fn parse(text: &str) -> Option<Self> {
        let n = k::ks_color_parse(text.as_bytes()).unwrap();
        (n != 0).then_some(Color(n as u32))
    }
    pub fn parse_hex(text: &str) -> Option<Self> {
        let n = k::ks_color_parse_hex(text.as_bytes()).unwrap();
        (n != 0).then_some(Color(n as u32))
    }
    pub(crate) fn from_linear_srgb(c: [f64; 3], a: f64) -> Self {
        let [r, g, b] = c.map(f64::to_bits);
        Color(k::ks_color_from_linear_srgb(r, g, b, a.to_bits()).unwrap())
    }
    pub(super) fn k_css(mut f: impl FnMut(&mut [u8]) -> i64) -> Option<Box<str>> {
        let mut dst = vec![0; 128];
        let mut n = f(&mut dst);
        if n == -1 {
            return None;
        }
        if n < -1 {
            dst.resize((-2 - n) as usize, 0);
            n = f(&mut dst)
        }
        dst.truncate(n.try_into().unwrap());
        Some(String::from_utf8(dst).unwrap().into_boxed_str())
    }
}
