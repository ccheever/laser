use crate::k;
use exact_engine_api::Metrics;
use exact_scene::text::{AxisOffer, Measurement, StyledPlatform, WhiteSpace};

pub const SIZE: f32 = 16.0;
pub const LINE: u32 = 18;
pub const ASCENT: u32 = 13;
pub fn scale(v: f32) -> u32 {
    k::lx_scale(v.to_bits()).unwrap()
}
pub fn pixels(v: f32) -> u32 {
    k::lx_pixels(v.to_bits()).unwrap()
}
pub fn width(s: &str) -> u32 {
    k::lx_width(s.as_bytes()).unwrap()
}
pub fn glyph(c: char) -> (u32, &'static [u16]) {
    static ROWS: std::sync::OnceLock<Vec<[u16; 18]>> = std::sync::OnceLock::new();
    let rows = ROWS.get_or_init(|| {
        (32..=126)
            .map(|ch| std::array::from_fn(|i| k::lx_glyph(ch, i as u32).unwrap() as u16))
            .collect()
    });
    (
        k::lx_glyph(c as u32, LINE).unwrap(),
        &rows[k::lx_glyph_index(c as u32).unwrap() as usize],
    )
}
fn mode(ws: WhiteSpace) -> u32 {
    match ws {
        WhiteSpace::Nowrap => 1,
        WhiteSpace::Pre => 2,
        WhiteSpace::PreWrap => 3,
        WhiteSpace::PreLine => 4,
        _ => 0,
    }
}
pub fn wrap(s: &str, limit: Option<u32>, space: WhiteSpace) -> Vec<String> {
    let mut bytes = vec![0; 2 * s.len() + 1];
    let n = k::lx_wrap(
        s.as_bytes(),
        limit.unwrap_or(u32::MAX),
        mode(space),
        &mut bytes,
    )
    .unwrap();
    assert_ne!(n, u64::MAX);
    std::str::from_utf8(&bytes[..n as u32 as usize])
        .unwrap()
        .split_terminator('\n')
        .map(String::from)
        .collect()
}
pub struct Measurer;
impl StyledPlatform for Measurer {
    fn measure(&self, request: &Measurement<'_>) -> Metrics {
        let text: String = request.runs.iter().map(|run| run.text.as_ref()).collect();
        let size = request.runs.first().map_or(SIZE, |r| r.style.font_size);
        let (offer, width) = match request.width {
            AxisOffer::Definite(x) => (0, x.to_bits()),
            AxisOffer::MinContent => (1, 0),
            AxisOffer::MaxContent => (2, 0),
        };
        let mut work = vec![0; 2 * text.len() + 1];
        let mut m = [0; 3];
        assert!(k::lx_measure(
            text.as_bytes(),
            size.to_bits(),
            offer,
            width,
            mode(request.paragraph.white_space),
            &mut work,
            &mut m
        )
        .unwrap());
        Metrics::new(m[0] as f32, m[1] as f32, m[2] as f32)
    }
}
