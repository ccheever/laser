impl Paragraph {
    pub(super) fn legacy_ranges(
        &self,
        line: &LineRecord,
        base: usize,
    ) -> Vec<(usize, LayoutPoint, i32)> {
        let result = self.stock_ranges(line, base);
        let v: Vec<_> = result
            .iter()
            .flat_map(|(a, p, w)| {
                [
                    *a as u64,
                    p.x.raw() as u32 as u64,
                    p.y.raw() as u32 as u64,
                    *w as u32 as u64,
                ]
            })
            .collect();
        println!(
            "{}",
            serde_json::json!(["legacy", self.lc_pack_line(line, base), v])
        );
        result
    }
}
pub(crate) fn lc_cases() {
    tests::one_published_break_covers_crlf_across_source_segments();
    tests::omitted_ranges_use_a_tab_gap_and_a_blank_forced_line();
    use exact_layout::{Glyph, LineGlyph};
    let u = LayoutUnit::from_raw;
    for ch in ['\t', '\n', '\u{200e}', '\u{200f}', '\u{61c}'] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            for (a, b, adv) in [
                (35, 99, 1.),
                (99, 35, 1.),
                (-1, 0, 0.0078125),
                (-5, 3, -0.0078125),
                (1, 5, f32::NAN),
                (1, 5, f32::INFINITY),
            ] {
                let p = Paragraph {
                    controls: vec![(0..1, ch), (8..9, ch), (13..14, ch)],
                    direction,
                    ..Default::default()
                };
                let glyph = |i: usize, x: i32| LineGlyph {
                    glyph: Glyph {
                        id: 48,
                        advance: adv,
                        x_offset: 0.,
                        y_offset: 0.,
                        cluster: 0,
                    },
                    source: i..i + 1,
                    face: 0,
                    position: LayoutPoint { x: u(x), y: u(22) },
                };
                let line = LineRecord {
                    source: 0..3,
                    glyphs: vec![glyph(2, b), glyph(0, a)],
                    ..Default::default()
                };
                p.legacy_ranges(&line, 7);
            }
        }
    }
}
