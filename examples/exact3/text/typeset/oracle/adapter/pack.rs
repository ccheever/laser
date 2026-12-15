// Lossless projection of fields read by law. Keep even malformed ranges,
// repeated clusters and arbitrary visual order for the checker in K.
use exact_layout::{Direction, TextStyle, WhiteSpace};
use exact_text::{items::Flow, lines::Line};

pub fn pack(lines: &[Line], flow: &Flow, styles: &[TextStyle], direction: Direction) -> Vec<u32> {
    let mut v = vec![
        (direction == Direction::Rtl) as u32,
        (!flow.edges.is_empty()) as u32,
        flow.cells.len() as u32,
        lines.len() as u32,
    ];
    for (i, c) in flow.cells.iter().enumerate() {
        let s = flow.source(i);
        let mode = match styles[flow.style(i)].white_space {
            WhiteSpace::Normal => 0,
            WhiteSpace::Nowrap => 1,
            WhiteSpace::PreLine => 2,
            WhiteSpace::Pre => 3,
            WhiteSpace::PreWrap => 4,
            WhiteSpace::BreakSpaces => 5,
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
            c.byte() as u32,
            s.start as u32,
            s.end as u32,
            kind,
            mode,
            c.ch() as u32,
        ]);
    }
    for l in lines {
        v.extend([
            l.bytes.start as u32,
            l.bytes.end as u32,
            l.source.start as u32,
            l.source.end as u32,
            l.origin.raw() as u32,
            l.baseline.raw() as u32,
            l.height.raw() as u32,
            l.forced as u32,
            l.empty_inline_line as u32,
            l.shifted_baselines as u32,
            l.discretionary.is_some() as u32,
            l.discretionary.unwrap_or_default() as u32,
            l.glyphs.len() as u32,
            l.text_ranges.len() as u32,
            ((l.discretionary.unwrap_or_default() as u64) >> 32) as u32,
        ]);
        for g in &l.glyphs {
            v.extend([
                g.glyph.cluster,
                g.source.start as u32,
                g.source.end as u32,
                g.inline.raw() as u32,
                g.glyph.advance.to_bits(),
            ]);
        }
        for i in &l.text_ranges {
            let r = &i.range;
            v.extend([
                i.byte as u32,
                r.source.start as u32,
                r.source.end as u32,
                r.character as u32,
                r.position.x.raw() as u32,
                r.position.y.raw() as u32,
                r.width.raw() as u32,
                i.glyphs_before as u32,
                i.gap.raw() as u32,
                i.advance.raw() as u32,
            ]);
        }
    }
    v
}
