use crate::k;

pub fn pack_rgba(r: u8, g: u8, b: u8, a: u8) -> u32 {
    k::svg_pack_rgba(r, g, b, a).unwrap()
}
fn packed(x: u64) -> Option<u32> {
    (x != 0).then_some(x as u32)
}
pub fn parse_hex(s: &str) -> Option<u32> {
    packed(k::svg_parse_hex(s.as_bytes()).unwrap())
}
pub fn parse_srgb(s: &str) -> Option<u32> {
    packed(k::svg_parse_srgb(s.as_bytes()).unwrap())
}
pub fn top_level_comma(s: &str) -> Option<usize> {
    let i = k::svg_top_level_comma(s.as_bytes()).unwrap();
    (i != u32::MAX).then_some(i as usize)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParsedColor {
    Fixed(u32),
    LightDark(u32, u32),
    Unsupported(&'static str),
}
fn decode(c: k::SvgPaint) -> Option<ParsedColor> {
    use ParsedColor::*;
    Some(match c.kind {
        0 => return None,
        1 => Fixed(c.a),
        2 => LightDark(c.a, c.b),
        3 => Unsupported("role"),
        4 => Unsupported("platform"),
        5 => Unsupported("profiled"),
        6 => Unsupported("wide-gamut"),
        _ => unreachable!(),
    })
}
pub fn parse_color_value(s: &str) -> Option<ParsedColor> {
    decode(k::svg_parse_color_value(s.as_bytes()).unwrap())
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SvgPaint {
    None,
    CurrentColor,
    Color(ParsedColor),
    Url(String),
}
impl SvgPaint {
    pub fn parse(s: &str) -> Option<Self> {
        let p = k::svg_parse_paint(s.as_bytes()).unwrap();
        Some(match p.kind {
            7 => Self::None,
            8 => Self::CurrentColor,
            9 => Self::Url(s[p.a as usize..p.b as usize].into()),
            _ => Self::Color(decode(p)?),
        })
    }
}
