fn prepared(set: Pending, past: u32) -> PreparedSet {
    let (id, [w, h]) = (set.id.get(), set.size);
    let mut rows: Vec<u32> = set
        .glyphs
        .iter()
        .flat_map(|g| {
            [
                g.character as u32,
                g.cell[0],
                g.cell[1],
                g.cell[2],
                g.cell[3],
                g.advance.to_bits(),
                g.offset.x.to_bits(),
                g.offset.y.to_bits(),
            ]
        })
        .collect();
    let pairs: Vec<u32> = set
        .kerning
        .iter()
        .flat_map(|&((a, b), v)| [a as u32, b as u32, v.to_bits()])
        .collect();
    let status = crate::g2::g2_picture_rows(
        w,
        h,
        set.line_height.to_bits(),
        set.baseline.to_bits(),
        &rows,
        &pairs,
    )
    .unwrap();
    let c = (status >> 32) as u32;
    match status as u32 {
        0 => (),
        297 => refusal::glyph_image_limit(id, w, h, GLYPH_STRIDE),
        285 => refusal::glyph_lines(id),
        286 => refusal::glyph_duplicate(id),
        287 => refusal::glyph_cell(id, c),
        288 => refusal::glyph_advance(id, c),
        289 => refusal::glyph_offset(id, c),
        290 => refusal::glyph_kerning(id),
        _ => unreachable!(),
    }
    let index = crate::g2::g2_prepare_rows(past, 0, set.replacement as u32, &mut rows).unwrap();
    if index == u32::MAX {
        refusal::glyph_replacement(id, set.replacement as u32);
    }
    let glyphs = rows
        .chunks_exact(8)
        .map(|g| {
            Glyph::new(
                char::from_u32(g[0]).unwrap(),
                g[1..5].try_into().unwrap(),
                f32::from_bits(g[5]),
                exact_game_core::math::Vec2::new(f32::from_bits(g[6]), f32::from_bits(g[7])),
            )
        })
        .collect();
    PreparedSet {
        id: set.id,
        line_height: set.line_height,
        baseline: set.baseline,
        replacement: index as usize,
        glyphs,
        kerning: set.kerning,
    }
}
