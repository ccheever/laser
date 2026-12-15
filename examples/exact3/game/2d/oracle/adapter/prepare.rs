fn glyph_table(set: &GlyphSet) -> Vec<u32> {
    set.glyphs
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
        .collect()
}

pub(crate) fn prepare(source: &[GlyphSet]) -> Prepared {
    use crate::{g2, refusal};
    let mut sizes = Vec::new();
    let mut rows = Vec::new();
    for set in source {
        let id = set.id.get();
        let [w, h] = set.image_size;
        let glyphs = glyph_table(set);
        let pairs: Vec<_> = set
            .kerning
            .iter()
            .flat_map(|&((a, b), v)| [a as u32, b as u32, v.to_bits()])
            .collect();
        let status = g2::g2_validate_set(
            w,
            h,
            set.rgba.len() as u64,
            set.line_height.to_bits(),
            set.baseline.to_bits(),
            &glyphs,
            &pairs,
        )
        .unwrap();
        let c = (status >> 32) as u32;
        match status as u32 {
            0 => (),
            284 => refusal::glyph_image(id, w, h, set.rgba.len()),
            285 => refusal::glyph_lines(id),
            286 => refusal::glyph_duplicate(id),
            287 => refusal::glyph_cell(id, c),
            288 => refusal::glyph_advance(id, c),
            289 => refusal::glyph_offset(id, c),
            290 => refusal::glyph_kerning(id),
            _ => unreachable!(),
        }
        sizes.extend([u32::from(id), w, h]);
        rows.push(glyphs);
    }
    let mut places = vec![0; source.len() * 2 + 2];
    let result = g2::g2_pack_sets(&sizes, &mut places).unwrap();
    let i = (result >> 32) as usize;
    match result as u32 {
        0 => (),
        292 => refusal::glyph_set_id(source[i].id.get()),
        298 => refusal::glyph_atlas_limit(8192),
        297 => {
            refusal::glyph_image_limit(source[i].id.get(), sizes[3 * i + 1], sizes[3 * i + 2], 8192)
        }
        _ => unreachable!(),
    }
    let size = [places[0], places[1]];
    let mut rgba = vec![0; (size[0] * size[1] * 4) as usize];
    let mut sets = Vec::new();
    for ((set, mut words), xy) in source.iter().zip(rows).zip(places[2..].chunks_exact(2)) {
        let [w, h] = set.image_size;
        assert!(g2::g2_blit_set(xy[0], xy[1], size[0], w, h, &set.rgba, &mut rgba).unwrap());
        let replacement =
            g2::g2_prepare_rows(xy[0], xy[1], set.replacement as u32, &mut words).unwrap();
        if replacement == u32::MAX {
            refusal::glyph_replacement(set.id.get(), set.replacement as u32);
        }
        let glyphs = words
            .chunks_exact(8)
            .map(|g| {
                Glyph::new(
                    char::from_u32(g[0]).unwrap(),
                    g[1..5].try_into().unwrap(),
                    f32::from_bits(g[5]),
                    Vec2::new(f32::from_bits(g[6]), f32::from_bits(g[7])),
                )
            })
            .collect();
        sets.push(PreparedSet {
            id: set.id,
            line_height: set.line_height,
            baseline: set.baseline,
            replacement: replacement as usize,
            glyphs,
            kerning: set.kerning.clone(),
        });
    }
    Prepared { size, rgba, sets }
}
