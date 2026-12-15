use exact_layout::*;

pub fn pack(lines: &[LineRecord]) -> Vec<u32> {
    let mut v = vec![];
    for r in lines {
        let e = r.selection_extension.as_ref();
        v.extend([
            r.bytes.start as u32,
            r.bytes.end as _,
            r.source.start as _,
            r.source.end as _,
            r.origin.x.raw() as _,
            r.origin.y.raw() as _,
            r.height.raw() as _,
            r.baseline.raw() as _,
            r.used.raw() as _,
            r.forced as _,
            e.is_some() as _,
            e.map_or(0, |x| x.source.start as _),
            e.map_or(0, |x| x.source.end as _),
            e.map_or(0, |x| x.advance.raw() as _),
            r.inline_extent[0].raw() as _,
            r.inline_extent[1].raw() as _,
            r.glyphs.len() as _,
            r.text_ranges.len() as _,
            r.atomics.len() as _,
        ]);
        for g in &r.glyphs {
            v.extend([
                g.glyph.id,
                g.glyph.cluster,
                g.face,
                g.glyph.advance.to_bits(),
                g.glyph.x_offset.to_bits(),
                g.glyph.y_offset.to_bits(),
                g.source.start as _,
                g.source.end as _,
                g.position.x.raw() as _,
                g.position.y.raw() as _,
            ]);
        }
        for t in &r.text_ranges {
            v.extend([
                u32::from(t.character),
                t.source.start as _,
                t.source.end as _,
                t.position.x.raw() as _,
                t.position.y.raw() as _,
                t.width.raw() as _,
            ]);
        }
        for a in &r.atomics {
            v.extend([
                a.node.index,
                a.node.generation,
                a.source.start as _,
                a.source.end as _,
                a.bounds.x.raw() as _,
                a.bounds.y.raw() as _,
                a.bounds.width.raw() as _,
                a.bounds.height.raw() as _,
            ]);
        }
    }
    v
}
