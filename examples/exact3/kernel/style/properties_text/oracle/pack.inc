pub fn pack_fields(
    absolute: bool,
    m: &Monospace,
    runs: &[TextRun<'_>],
    p: &Paragraph,
    width: AxisOffer,
) -> ([u32; 13], String, Vec<u32>) {
    let (tag, w) = match width {
        AxisOffer::Definite(w) => (0, w),
        AxisOffer::MaxContent => (1, 0.),
        AxisOffer::MinContent => (2, 0.),
    };
    let meta = [
        m.advance_em.to_bits(),
        m.line_height_em.to_bits(),
        m.baseline_frac.to_bits(),
        p.strut.font_size.to_bits(),
        p.strut.line_height.unwrap_or_default().to_bits(),
        p.strut.line_height.is_some() as u32,
        p.white_space as u32,
        p.overflow_wrap as u32,
        tag,
        w.to_bits(),
        p.line_clamp,
        p.text_box_trim as u32,
        p.text_box_edge as u32,
    ];
    let mut data = Vec::new();
    let mut s = String::new();
    for run in runs {
        s.push_str(&run.text);
        data.extend([
            u32::try_from(if absolute { s.len() } else { run.text.len() }).unwrap(),
            run.style.font_size.to_bits(),
            run.style.letter_spacing.to_bits(),
            run.style.line_height.is_some() as u32,
            run.style.line_height.unwrap_or_default().to_bits(),
            run.edges.start.to_bits(),
            run.edges.end.to_bits(),
        ]);
        data.extend(match run.inline {
            Some(b) => [
                1,
                b.width.to_bits(),
                b.height.to_bits(),
                b.align as u32,
                b.shift.to_bits(),
            ],
            None => [0; 5],
        });
    }
    (meta, s, data)
}
