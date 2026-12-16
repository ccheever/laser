use super::Color;
use laser_style as k;
impl Color {
    pub fn parse(text: &str) -> Option<Self> {
        let input = Self::k_input(text, false)?;
        let n = k::ks_color_parse(input.as_bytes()).unwrap();
        (n != 0).then_some(Color(n as u32))
    }
    pub fn parse_hex(text: &str) -> Option<Self> {
        u32::try_from(text.len()).ok()?;
        let n = k::ks_color_parse_hex(text.as_bytes()).unwrap();
        (n != 0).then_some(Color(n as u32))
    }
    pub(crate) fn from_linear_srgb(c: [f64; 3], a: f64) -> Self {
        let [r, g, b] = c.map(f64::to_bits);
        Color(k::ks_color_from_linear_srgb(r, g, b, a.to_bits()).unwrap())
    }
    pub(super) fn k_input(text: &str, profile: bool) -> Option<&str> {
        const STEP: usize = 1 << 20;
        if text.len() <= STEP {
            return Some(text);
        }
        let mut state = [0u64; 3];
        let mut rest = text;
        while !rest.is_empty() {
            let (part, next) = rest.split_at(rest.floor_char_boundary(STEP));
            if !k::ks_color_window(profile, part.as_bytes(), &mut state).unwrap() {
                return None;
            }
            rest = next;
        }
        text.get(usize::try_from(state[1]).ok()?..usize::try_from(state[2]).ok()?)
    }
    pub(super) fn k_css(mut f: impl FnMut(&mut [u8]) -> i64) -> Option<Box<str>> {
        let mut dst = vec![0; 128];
        let mut n = f(&mut dst);
        if n == -1 {
            return None;
        }
        if n < -1 {
            let needed = u32::try_from(-2 - n).ok()?;
            dst.resize(needed as usize, 0);
            n = f(&mut dst)
        }
        dst.truncate(usize::try_from(n).ok()?);
        Some(String::from_utf8(dst).unwrap().into_boxed_str())
    }
}
