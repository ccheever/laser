// Observe the private stack only through the pinned public item sequence.
// Each case starts with an empty collector. A close may emit an additional
// zero-width empty-inline item before its own edge.
fn inline_cases() {
    let mut data = Vec::new();
    let mut seed = 0x338feeed_u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    for case in 0..96 {
        let mut items = Items::default();
        let mut input = vec![
            (1, 7, 41, 0),
            (1, 7, 42, 1),
            (2, 7, 42, 0),
            (2, 7, 41, 0),
            (1, 3, 4, 1),
            (2, 3, 5, 0),
            (2, 3, 4, 0),
            (1, 2, 0, 1),
            (2, 2, 0, 0),
            (1, 1, 3, 1),
            (1, 2, 3, 0),
            (2, 1, 3, 0),
            (2, 2, 3, 0),
            (1, 1, 1, 1),
            (1, 1, 1, 0),
            (2, 1, 1, 0),
            (2, 1, 1, 0),
        ];
        for _ in 0..case % 32 {
            let op = [1, 1, 2, 2, 2, 5, 6, 8][next() as usize % 8];
            input.push((op, next() % 4, next() % 3, next() % 2));
        }
        words(&mut data, &[input.len() as u32]);
        let z = LayoutUnit::ZERO;
        for (tag, index, generation, paint) in input {
            let node = NodeKey { index, generation };
            let kind = match tag {
                1 => ItemKind::InlineBoxStart {
                    node,
                    direction: Direction::Ltr,
                    continuation: false,
                    padding_start: z,
                    border_start: z,
                    margin_start: z,
                    vertical_align: Default::default(),
                    paint_only: paint != 0,
                },
                2 => ItemKind::InlineBoxEnd {
                    node,
                    padding_end: z,
                    border_end: z,
                    margin_end: z,
                },
                5 => ItemKind::ForcedBreak,
                6 => ItemKind::Tab,
                8 => ItemKind::BidiControl('\u{2067}'),
                _ => unreachable!(),
            };
            let before = items.items().len();
            items.push(kind, 13..15, 1);
            let emitted = &items.items()[before..];
            let empty = match emitted {
                [_] => 0,
                [Item {
                    kind: ItemKind::EmptyInline { decorated },
                    source,
                    style,
                    ..
                }, _] => {
                    assert_eq!(source, &(13..13));
                    assert_eq!(*style, 1);
                    1 + *decorated as u32
                }
                _ => panic!("unexpected item emission"),
            };
            words(
                &mut data,
                &[tag, index, generation, paint, before as u32, empty],
            );
        }
    }
    std::fs::write("inline.bin", data).unwrap();
}
