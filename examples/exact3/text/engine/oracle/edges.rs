// Observe the original borrowed queries, including reusing a public edge
// vector after replacing its contents and ties at the maximum byte offset.
fn edge_cases() {
    let z = LayoutUnit::ZERO;
    let mut items = Items::default();
    items.push_text("abcdefgh", 0, 0);
    items.push_text("ijklmnop", 8, 1);
    let mut f = phase::phase_one(&items, &[TextStyle::default(), TextStyle::default()]);
    let mut data = Vec::new();
    for n in [0, 1, 2, 3, 4, 7, 8, 17, 32, 63] {
        for sample in 0..16 {
            f.edges.clear();
            let key = [
                0,
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                8,
                9,
                10,
                12,
                15,
                16,
                4294967297,
                usize::MAX,
            ][sample];
            let left = sample % 14;
            let right = if sample % 3 == 0 {
                left + 1
            } else {
                (left + 4).min(15)
            };
            let mut rows = Vec::new();
            for i in 0..n {
                let at = if sample >= 14 && i >= n / 2 {
                    key
                } else {
                    (i * 13 + sample) / 17
                };
                let node = NodeKey {
                    index: i as u32,
                    generation: 4,
                };
                let paint_only = (i + sample) % 3 == 0;
                let open = (i + sample) % 4 >= 2;
                let kind = if open {
                    ItemKind::InlineBoxStart {
                        node,
                        direction: Direction::Ltr,
                        continuation: false,
                        padding_start: z,
                        border_start: z,
                        margin_start: z,
                        vertical_align: Default::default(),
                        paint_only,
                    }
                } else {
                    ItemKind::InlineBoxEnd {
                        node,
                        padding_end: z,
                        border_end: z,
                        margin_end: z,
                    }
                };
                f.edges.push(Item {
                    kind,
                    bytes: at..at,
                    source: i..i,
                    style: 0,
                });
                rows.extend((at as u64).to_le_bytes());
                rows.extend([if open { 1 } else { 2 }, paint_only as u8]);
            }
            let hits: Vec<_> = f.edges_at(key).map(|edge| edge.source.start).collect();
            let flags: Vec<_> = f.opening_decorations_at(key).map(|v| 1 + v as u8).collect();
            data.extend((key as u64).to_le_bytes());
            data.extend([
                n as u8,
                f.byte(left) as u8,
                f.byte(right) as u8,
                f.style(left) as u8,
                f.style(right) as u8,
                hits.len() as u8,
                // Even a miss must produce the correct empty subrange.
                hits.first()
                    .copied()
                    .unwrap_or_else(|| f.edges.partition_point(|edge| edge.bytes.start < key))
                    as u8,
                f.opens_inline_at(key) as u8,
                f.resumes_outer_text_at(key) as u8,
                f.same_text_item(left, right) as u8,
                flags.len() as u8,
            ]);
            data.extend(rows);
            data.extend(flags);
        }
    }
    std::fs::write("edges.bin", data).unwrap();
}
