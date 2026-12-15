use exact_layout::*;

pub fn pack(lines: &[LineRecord]) -> Vec<u32> {
    let mut v = vec![];
    for r in lines {
        let e = r.selection_extension.as_ref();
        v.extend([
            u32::try_from(r.bytes.start).expect("index exceeds K range"),
            u32::try_from(r.bytes.end).expect("index exceeds K range"),
            u32::try_from(r.source.start).expect("index exceeds K range"),
            u32::try_from(r.source.end).expect("index exceeds K range"),
            r.origin.x.raw() as _,
            r.origin.y.raw() as _,
            r.height.raw() as _,
            r.baseline.raw() as _,
            r.used.raw() as _,
            r.forced as _,
            e.is_some() as _,
            e.map_or(0, |x| {
                u32::try_from(x.source.start).expect("index exceeds K range")
            }),
            e.map_or(0, |x| {
                u32::try_from(x.source.end).expect("index exceeds K range")
            }),
            e.map_or(0, |x| x.advance.raw() as _),
            r.inline_extent[0].raw() as _,
            r.inline_extent[1].raw() as _,
            u32::try_from(r.glyphs.len()).expect("index exceeds K range"),
            u32::try_from(r.text_ranges.len()).expect("index exceeds K range"),
            u32::try_from(r.atomics.len()).expect("index exceeds K range"),
        ]);
        for g in &r.glyphs {
            v.extend([
                g.glyph.id,
                g.glyph.cluster,
                g.face,
                g.glyph.advance.to_bits(),
                g.glyph.x_offset.to_bits(),
                g.glyph.y_offset.to_bits(),
                u32::try_from(g.source.start).expect("index exceeds K range"),
                u32::try_from(g.source.end).expect("index exceeds K range"),
                g.position.x.raw() as _,
                g.position.y.raw() as _,
            ]);
        }
        for t in &r.text_ranges {
            v.extend([
                u32::from(t.character),
                u32::try_from(t.source.start).expect("index exceeds K range"),
                u32::try_from(t.source.end).expect("index exceeds K range"),
                t.position.x.raw() as _,
                t.position.y.raw() as _,
                t.width.raw() as _,
            ]);
        }
        for a in &r.atomics {
            v.extend([
                a.node.index,
                a.node.generation,
                u32::try_from(a.source.start).expect("index exceeds K range"),
                u32::try_from(a.source.end).expect("index exceeds K range"),
                a.bounds.x.raw() as _,
                a.bounds.y.raw() as _,
                a.bounds.width.raw() as _,
                a.bounds.height.raw() as _,
            ]);
        }
    }
    v
}
