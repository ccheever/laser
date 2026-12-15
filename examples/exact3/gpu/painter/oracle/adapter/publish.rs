// The public tuple field remains a Vec for clients that construct it directly.
// Decode the record actually published by K for each convenience method.
pub(crate) fn publish(out: &mut Vec<PainterCommand>, value: PainterCommand) {
    let (tag, payload) = command_words(&value, out.len().try_into().unwrap());
    let mut record = vec![0; 4 + payload.len()];
    assert!(gp_engine::gp_list_init(&mut record).unwrap());
    assert!(gp_engine::gp_append(&mut record, tag, &payload).unwrap());
    let mut cursor = [2, 0];
    assert_eq!(gp_engine::gp_visit(&record, &mut cursor).unwrap(), 0);
    let p = &record[4..cursor[0] as usize];
    let color = |x: u32| {
        let [r, g, b, a] = x.to_be_bytes();
        Color { r, g, b, a }
    };
    out.push(match record[2] {
        0 => PainterCommand::Save,
        1 => PainterCommand::Restore,
        3 => PainterCommand::Clip {
            path: crate::path::unpack_path(&p[7..]),
            rule: [crate::FillRule::NonZero, crate::FillRule::EvenOdd][p[0] as usize],
            transform: Transform(std::array::from_fn(|i| f32::from_bits(p[i + 1]))),
        },
        7 => PainterCommand::GlyphRuns {
            origin: [p[0], p[1]].map(f32::from_bits),
            default_color: color(p[2]),
            doc: crate::document::unpack(&p[3..]),
        },
        8 => PainterCommand::BlurRect {
            x: p[0],
            y: p[1],
            width: p[2],
            height: p[3],
            sigma: f32::from_bits(p[4]),
            tint: (p[5] != 0).then(|| color(p[6])),
        },
        _ => unreachable!(),
    });
}
