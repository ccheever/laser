// Lossless projection of fields read by law. Keep even malformed ranges,
// repeated clusters and arbitrary visual order for the checker in K.
use exact_layout::{Direction, TextStyle, WhiteSpace};
use exact_text::{items::Flow, lines::Line};

// Normal packets have one word per position. Only allocate the parallel
// high words when a line contains a position wider than the flow ABI.
fn position(high: &mut Vec<u32>, index: usize, value: usize) -> u32 {
    let upper = ((value as u64) >> 32) as u32;
    if upper != 0 {
        high.resize(index + 1, 0);
        high[index] = upper;
    }
    (value as u64 & u64::from(u32::MAX)) as u32
}

pub fn pack(
    lines: &[Line],
    flow: &Flow,
    styles: &[TextStyle],
    direction: Direction,
) -> Result<Vec<u32>, &'static str> {
    let narrow =
        |n: usize| u32::try_from(n).map_err(|_| "flow or record storage exceeds the K slice ABI");
    narrow(flow.text.len())?;
    let mut high = Vec::new();
    let mut v = vec![
        (direction == Direction::Rtl) as u32,
        (!flow.edges.is_empty()) as u32,
        narrow(flow.cells.len())?,
        narrow(lines.len())?,
    ];
    for (i, c) in flow.cells.iter().enumerate() {
        let s = flow.source(i);
        let mode = match styles.get(flow.style(i)).map(|s| s.white_space) {
            None => u32::MAX,
            Some(WhiteSpace::Normal) => 0,
            Some(WhiteSpace::Nowrap) => 1,
            Some(WhiteSpace::PreLine) => 2,
            Some(WhiteSpace::Pre) => 3,
            Some(WhiteSpace::PreWrap) => 4,
            Some(WhiteSpace::BreakSpaces) => 5,
        };
        let kind = if c.is_text() {
            0
        } else if c.is_forced_break() {
            1
        } else if c.is_tab() {
            2
        } else if c.is_soft_hyphen() {
            3
        } else if c.is_bidi_control() {
            4
        } else {
            5
        };
        v.extend([
            narrow(c.byte())?,
            narrow(s.start)?,
            narrow(s.end)?,
            kind,
            mode,
            c.ch() as u32,
        ]);
    }
    for l in lines {
        let base = v.len();
        v.extend([
            position(&mut high, base, l.bytes.start),
            position(&mut high, base + 1, l.bytes.end),
            position(&mut high, base + 2, l.source.start),
            position(&mut high, base + 3, l.source.end),
            l.origin.raw() as u32,
            l.baseline.raw() as u32,
            l.height.raw() as u32,
            l.forced as u32,
            l.empty_inline_line as u32,
            l.shifted_baselines as u32,
            l.discretionary.is_some() as u32,
            l.discretionary.unwrap_or_default() as u32,
            narrow(l.glyphs.len())?,
            narrow(l.text_ranges.len())?,
            ((l.discretionary.unwrap_or_default() as u64) >> 32) as u32,
        ]);
        for g in &l.glyphs {
            let base = v.len();
            v.extend([
                g.glyph.cluster,
                position(&mut high, base + 1, g.source.start),
                position(&mut high, base + 2, g.source.end),
                g.inline.raw() as u32,
                g.glyph.advance.to_bits(),
            ]);
        }
        for i in &l.text_ranges {
            let r = &i.range;
            let base = v.len();
            v.extend([
                position(&mut high, base, i.byte),
                position(&mut high, base + 1, r.source.start),
                position(&mut high, base + 2, r.source.end),
                r.character as u32,
                r.position.x.raw() as u32,
                r.position.y.raw() as u32,
                r.width.raw() as u32,
                position(&mut high, base + 7, i.glyphs_before),
                i.gap.raw() as u32,
                i.advance.raw() as u32,
            ]);
        }
    }
    if !high.is_empty() {
        v[0] |= 2;
        high.resize(v.len(), 0);
        v.extend(high);
    }
    narrow(v.len())?;
    Ok(v)
}
