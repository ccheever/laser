use exact_kernel_style::{LineHeight, StyleId, StyleProps};
use exact_layout::LayoutUnit;

pub fn pack(text: &str, style: &StyleProps, em: f32, textarea: bool) -> Vec<u8> {
    let (tag, line) = match style.line_height {
        LineHeight::Normal => (0, 0.0),
        LineHeight::Number(x) => (1, x),
        LineHeight::Length(x) => (2, x),
    };
    let flags = (textarea as u32) << 2 | (style.mask.has(StyleId::WhiteSpace) as u32) << 3;
    let mut dst: Vec<u8> = [
        flags,
        0,
        0,
        em.to_bits(),
        tag,
        line.to_bits(),
        style.letter_spacing.to_bits(),
        style.white_space as u32,
        style.overflow_wrap as u32,
        style.line_clamp,
        style.text_box_trim as u32,
        style.text_box_edge as u32,
    ]
    .into_iter()
    .flat_map(u32::to_le_bytes)
    .collect();
    dst.extend(text.as_bytes());
    dst
}

pub fn offer(mut input: Vec<u8>, known: [Option<LayoutUnit>; 2]) -> Vec<u8> {
    for (i, unit) in known.into_iter().enumerate() {
        if let Some(unit) = unit {
            input[0] |= 1 << i;
            input[4 + 4 * i..8 + 4 * i].copy_from_slice(&unit.raw().to_le_bytes());
        }
    }
    input
}
