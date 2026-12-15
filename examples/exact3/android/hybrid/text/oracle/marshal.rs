use exact_engine_api::{Measurement, Metrics};
use exact_scene::text::{AxisOffer, ResolvedStyle};
pub fn style(s: ResolvedStyle, end: u32) -> [u32; 7] {
    [
        end,
        s.font_size.to_bits(),
        s.font_weight as u32,
        s.font_family as u32,
        s.font_style as u32,
        s.font_variant_numeric as u32,
        s.line_height.unwrap_or(0.).to_bits(),
    ]
}
pub fn rows(r: &Measurement<'_>) -> (Vec<u8>, Vec<u32>, u32, u32) {
    let mut text = Vec::new();
    let mut styles = style(r.paragraph.strut, 0).to_vec();
    for run in r.runs {
        text.extend(run.text.as_bytes());
        styles.extend(style(run.style, text.len() as u32));
    }
    let (kind, width) = match r.width {
        AxisOffer::Definite(v) => (0, v.to_bits()),
        AxisOffer::MinContent => (1, 0),
        AxisOffer::MaxContent => (2, 0),
    };
    (text, styles, kind, width)
}
pub fn bits(r: Metrics) -> [u32; 3] {
    [r.width.to_bits(), r.height.to_bits(), r.baseline.to_bits()]
}
pub fn from_bits(v: [u32; 3]) -> Metrics {
    let [width, height, baseline] = v.map(f32::from_bits);
    Metrics {
        width,
        height,
        baseline,
    }
}
