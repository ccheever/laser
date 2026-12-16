fn fields(s: &StyleProps) -> [u64; 47] {
    use exact_kernel_style::LineHeight;
    let mut row = [0; 47];
    row[..23].copy_from_slice(&[
        s.font_size.to_bits() as u64,
        s.font_weight as u64,
        s.font_style as u64,
        s.font_stretch.to_bits() as u64,
        s.font_variation_settings.axes().len() as u64,
        s.font_optical_sizing as u64,
        s.font_family as u64,
        match s.line_height {
            LineHeight::Normal => 0,
            LineHeight::Number(v) => 1 << 32 | v.to_bits() as u64,
            LineHeight::Length(v) => 2 << 32 | v.to_bits() as u64,
        },
        s.letter_spacing.to_bits() as u64,
        s.font_variant_numeric as u64,
        s.font_variant_ligatures as u64,
        s.font_feature_settings.features().len() as u64,
        s.direction as u64,
        s.text_align as u64,
        s.line_clamp as u64,
        s.text_overflow as u64,
        s.overflow_wrap as u64,
        s.white_space as u64,
        s.text_wrap_style as u64,
        s.text_indent.to_bits() as u64,
        s.hyphens as u64,
        s.text_box_trim as u64,
        s.text_box_edge as u64,
    ]);
    for (i, &(t, v)) in s.font_variation_settings.axes().iter().enumerate() {
        row[23 + i] = t as u64 | (v.to_bits() as u64) << 32;
    }
    for (i, &(t, v)) in s.font_feature_settings.features().iter().enumerate() {
        row[31 + i] = t as u64 | (v as u64) << 32;
    }
    row
}
