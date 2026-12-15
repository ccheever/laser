use exact_schema::{ControlKind, NodeType, Paragraph, TextStyle};

// PINNED_DEFAULTS

fn main() {
    let control = ControlKind::from_parts(NodeType::Control, None, None, false).unwrap();
    assert_eq!(control, UNNAMED_CONTROL);
    let style = TextStyle::initial();
    let plain = Paragraph::initial(style);
    for stretch in [0., 1.] {
        for clamp in [0, 1] {
            let mut s = measure_style();
            let mut p = measure_paragraph(style);
            s.font_stretch += stretch;
            p.line_clamp += clamp;
            assert_eq!(measure_paragraph(s).strut, s);
            assert!(s.font_variations.is_empty() && s.font_features.is_empty());
            let words = [
                s.font_size.to_bits(), u32::from(s.font_weight), s.font_style as u32,
                s.font_stretch.to_bits(), s.font_optical_sizing as u32, u32::from(s.font_family),
                u32::from(s.line_height.is_some()), s.letter_spacing.to_bits(),
                u32::from(s.font_variant_numeric), u32::from(s.font_variant_ligatures),
                u32::from(s.bold_text), p.markup as u32, p.direction as u32,
                p.text_align as u32, p.line_clamp, p.text_overflow as u32,
                p.overflow_wrap as u32, p.white_space as u32, p.text_wrap_style as u32,
                p.text_indent.to_bits(), p.hyphens as u32, p.text_box_trim as u32,
                p.text_box_edge as u32, control as u32, u32::from(s == style),
                u32::from(p == plain), u32::from(stretch != 0.), clamp,
            ];
            println!("{words:?}");
        }
    }
}
