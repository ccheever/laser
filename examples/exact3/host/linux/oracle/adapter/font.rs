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
            .map(|ch| {
                std::array::from_fn(|i| k::lx_glyph(ch, u32::try_from(i).unwrap()).unwrap() as u16)
            })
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
fn workspace(n: u32) -> Vec<u8> {
    let size =
        u32::try_from(k::lx_wrap_room(n).unwrap()).expect("line buffer exceeds portable size");
    vec![0; size as usize]
}
pub fn wrap(s: &str, limit: Option<u32>, space: WhiteSpace) -> Vec<String> {
    let mut bytes = workspace(s.len().try_into().unwrap());
    let n = k::lx_wrap(
        s.as_bytes(),
        limit.unwrap_or(u32::MAX),
        mode(space),
        &mut bytes,
    )
    .unwrap();
    assert_ne!(n, u64::MAX);
    let published = &bytes[..n as u32 as usize];
    let mut lines = Vec::new();
    let mut start = 0;
    while start < published.len() {
        let end = k::lx_line_end(published, start.try_into().unwrap()).unwrap() as usize;
        lines.push(
            std::str::from_utf8(&published[start..end])
                .unwrap()
                .to_owned(),
        );
        start = end + 1;
    }
    lines
}
pub struct Measurer;
impl StyledPlatform for Measurer {
    fn measure(&self, request: &Measurement<'_>) -> Metrics {
        let total = request
            .runs
            .iter()
            .try_fold(0u32, |n, r| {
                n.checked_add(u32::try_from(r.text.len()).ok()?)
            })
            .expect("run buffer exceeds portable size");
        let mut text = vec![0; total as usize];
        let mut cursor = u64::from(SIZE.to_bits()) << 32;
        for (i, run) in request.runs.iter().enumerate() {
            cursor = k::lx_run(
                cursor,
                i == 0,
                run.style.font_size.to_bits(),
                run.text.as_bytes(),
                &mut text,
            )
            .unwrap();
            assert_ne!(cursor, u64::MAX);
        }
        let size = (cursor >> 32) as u32;
        let (offer, width) = match request.width {
            AxisOffer::Definite(x) => (0, x.to_bits()),
            AxisOffer::MinContent => (1, 0),
            AxisOffer::MaxContent => (2, 0),
        };
        let mut work = workspace(cursor as u32);
        let mut m = [0; 3];
        assert!(k::lx_measure(
            &text[..cursor as u32 as usize],
            size,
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
