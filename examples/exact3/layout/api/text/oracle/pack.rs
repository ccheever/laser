use exact_layout::*;

pub fn pack(lines: &[LineRecord]) -> Vec<u32> {
    let mut v = vec![];
    for r in lines {
        let start = v.len();
        // Leave the common 32-bit wire representation unchanged. For a wide
        // record append a parallel plane containing the high halves.
        let mut upper = Vec::new();
        let mut low = |i: usize, n: usize| {
            let hi = (n as u64 >> 32) as u32;
            if hi != 0 {
                upper.push((i, hi));
            }
            n as u32
        };
        let e = r.selection_extension.as_ref();
        v.extend([
            low(v.len() + 0, r.bytes.start),
            low(v.len() + 1, r.bytes.end),
            low(v.len() + 2, r.source.start),
            low(v.len() + 3, r.source.end),
            r.origin.x.raw() as _,
            r.origin.y.raw() as _,
            r.height.raw() as _,
            r.baseline.raw() as _,
            r.used.raw() as _,
            r.forced as _,
            e.is_some() as _,
            e.map_or(0, |x| low(v.len() + 11, x.source.start)),
            e.map_or(0, |x| low(v.len() + 12, x.source.end)),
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
                low(v.len() + 6, g.source.start),
                low(v.len() + 7, g.source.end),
                g.position.x.raw() as _,
                g.position.y.raw() as _,
            ]);
        }
        for t in &r.text_ranges {
            v.extend([
                u32::from(t.character),
                low(v.len() + 1, t.source.start),
                low(v.len() + 2, t.source.end),
                t.position.x.raw() as _,
                t.position.y.raw() as _,
                t.width.raw() as _,
            ]);
        }
        for a in &r.atomics {
            v.extend([
                a.node.index,
                a.node.generation,
                low(v.len() + 2, a.source.start),
                low(v.len() + 3, a.source.end),
                a.bounds.x.raw() as _,
                a.bounds.y.raw() as _,
                a.bounds.width.raw() as _,
                a.bounds.height.raw() as _,
            ]);
        }
        if !upper.is_empty() {
            v[start + 9] |= 1 << 31;
            let end = v.len();
            v.resize(end + (end - start), 0);
            for (i, hi) in upper {
                v[end + (i - start)] = hi;
            }
        }
    }
    v
}
