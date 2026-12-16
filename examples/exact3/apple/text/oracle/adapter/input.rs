pub(crate) fn input(s: TextStyle) -> Vec<u32> {
    let axes = s.font_variations.axes();
    let features = s.font_features.features();
    let mut row = vec![s.font_size.to_bits(), s.font_weight.into(), s.font_style as u32,
        s.font_stretch.to_bits(), s.font_optical_sizing as u32, s.font_family.into(),
        s.line_height.is_some() as u32, s.line_height.unwrap_or_default().to_bits(),
        s.letter_spacing.to_bits(), s.font_variant_numeric.into(), s.font_variant_ligatures.into(),
        s.bold_text as u32, axes.len() as u32, features.len() as u32];
    for &(tag, value) in axes { row.extend([tag, value.to_bits()]); }
    for &(tag, value) in features { row.extend([tag, value]); }
    row
}

pub(crate) fn paragraph_input(p: Paragraph) -> Vec<u32> {
    let mut row = input(p.strut);
    row.extend([p.markup as u32, p.direction as u32, p.text_align as u32, p.line_clamp,
        p.text_overflow as u32, p.overflow_wrap as u32, p.white_space as u32,
        p.text_wrap_style as u32, p.text_indent.to_bits(), p.hyphens as u32,
        p.text_box_trim as u32, p.text_box_edge as u32]);
    row
}
pub(crate) fn axis(a: AxisOffer) -> (u32,u32) {
    match a {
        AxisOffer::Definite(w) => (0,w.to_bits()),
        AxisOffer::MinContent => (1,0),
        AxisOffer::MaxContent => (2,0),
    }
}
