pub fn describe(seen: &Seen) -> Option<Reported2d> {
    let mut data = [0; 6];
    if !crate::g2::g2_describe(
        seen.producer.as_bytes(),
        cfg!(debug_assertions),
        seen.record.sort,
        seen.record.words[1],
        &mut data,
    )
    .unwrap()
    {
        return None;
    }
    let kind = match data[0] {
        0 => DrawnKind::Sprite,
        1 => DrawnKind::Glyph(char::from_u32(data[1]).unwrap()),
        2 => DrawnKind::Circle,
        3 => DrawnKind::Ring,
        4 => DrawnKind::Arc,
        5 => DrawnKind::Box,
        6 => DrawnKind::Line,
        7 => DrawnKind::Capsule,
        9 => DrawnKind::TextGlyph,
        _ => unreachable!(),
    };
    Some(Reported2d {
        rect: seen.placed.rect,
        depth: seen.placed.depth,
        layer: data[2] as i16,
        order: if data[4] == 0 {
            Order::Y
        } else {
            Order::Key(data[5] as i32)
        },
        blend: [Blend::Opaque, Blend::Alpha, Blend::Add][data[3] as usize],
        kind,
        colour: seen.placed.tint,
    })
}
pub fn describe_text(seen: &Seen) -> Option<ReportedText> {
    let mut data = [0; 3];
    crate::g2::g2_describe_text(
        seen.producer.as_bytes(),
        seen.record.words[0],
        seen.record.words[1],
        &mut data,
    )
    .unwrap()
    .then(|| ReportedText {
        rect: seen.placed.rect,
        characters: data[0] as u8,
        lines: data[1] as u8,
        replaced: data[2] as u8,
    })
}
pub fn text_layout_digest() -> u64 {
    crate::g2::g2_text_layout_digest().unwrap()
}
pub(crate) fn local_bounds<S: Sample + ?Sized>(
    posed: &exact_game_render_core::Posed<'_>,
    source: &S,
) -> Option<([f32; 4], i32, [u8; 4], f32)> {
    let [colour, meta] = posed.record.words;
    let p = posed.payload;
    let sample = match crate::g2::g2_bounds_request(meta, p.len().try_into().ok()?).unwrap() {
        0 => return None,
        1 => 0,
        2 => u32::from_le_bytes(source.sample(meta, p[40..44].try_into().unwrap())),
        _ => unreachable!(),
    };
    let mut w = [0; 7];
    assert!(crate::g2::g2_bounds(meta, colour, sample, cfg!(debug_assertions), p, &mut w).unwrap());
    Some((
        [w[0], w[1], w[2], w[3]].map(f32::from_bits),
        w[4] as i16 as i32,
        w[5].to_le_bytes(),
        f32::from_bits(w[6]),
    ))
}
