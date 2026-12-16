#[test]
fn te_generated_edits() {
    use exact_layout::{Direction, Epoch, LayoutUnit, LengthValue, NodeKey, VerticalAlign};
    let mut seed = 29u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as usize
    };
    let words = [
        "",
        " ",
        "שלום",
        "\u{2068}",
        "\u{2069}",
        "\r\n",
        "\u{ad}",
        "x\ty",
        "\u{200d}",
        "🇦🇧",
        "e\u{301}",
        "a\0b",
        "مرحبا",
        "\u{2028}",
        "🦀",
        "abc",
    ];
    let zero = LayoutUnit::ZERO;
    let mut n = 0u32;
    let mut rejected = 0u32;
    let mut windows = 0u32;
    let mut invalid = 0u32;
    for byte in 0..=255u8 {
        if core::str::from_utf8(&[byte]).is_err() {
            invalid += 1;
        }
    }
    for i in 0..1_000_000 {
        let mut text = String::new();
        let mut items = Items::default();
        let depth = if i == 0 { 512 } else { draw() % 5 };
        let style = if i % 17 == 0 { usize::MAX } else { draw() % 19 };
        let payloads = [
            0x80000000, 0, 0x7f800000, 0xff800000, 0x7fc00123, 1, 0x40900000,
        ];
        let value = f32::from_bits(payloads[(i as usize / 5) % payloads.len()]);
        let align = match i % 5 {
            0 => VerticalAlign::Sub,
            1 => VerticalAlign::Middle,
            2 => VerticalAlign::Length(LengthValue::Percent(value)),
            3 => VerticalAlign::Length(LengthValue::Px(value)),
            _ => VerticalAlign::Length(LengthValue::AuthoredPercent(
                ["12.75", "-123456789123.125", "1e-200"][(i as usize / 5) % 3]
                    .parse()
                    .unwrap(),
            )),
        };
        let node = |index: usize| NodeKey {
            index: index as u32,
            generation: 3,
        };
        let mut push = |items: &mut Items, text: &mut String, style: usize| {
            let part = words[(draw() >> 8) % words.len()];
            items.push_text(part, text.len(), style);
            text.push_str(part);
        };
        for j in 0..depth {
            if j % 2 == 0 {
                push(&mut items, &mut text, style)
            }
            items.push(
                ItemKind::InlineBoxStart {
                    node: node(j),
                    direction: Direction::Rtl,
                    continuation: j % 3 == 0,
                    padding_start: zero,
                    border_start: zero,
                    margin_start: zero,
                    vertical_align: align,
                    paint_only: j % 2 == 0,
                },
                text.len()..text.len(),
                j,
            );
        }
        if i % 7 != 0 {
            push(&mut items, &mut text, style)
        }
        let marker = match i % 6 {
            0 => Some(ItemKind::ForcedBreak),
            1 => Some(ItemKind::Tab),
            2 => Some(ItemKind::SoftHyphen),
            3 => Some(ItemKind::BidiControl('\u{2069}')),
            4 => Some(ItemKind::AtomicInline {
                node: node(999),
                width: LayoutUnit::from_raw(i),
                height: zero,
                baseline: zero,
                vertical_align: align,
                out_of_flow: i % 4 == 0,
            }),
            _ => None,
        };
        if let Some(kind) = marker {
            items.push(kind, text.len()..text.len(), style)
        }
        for j in (0..depth).rev() {
            items.push(
                ItemKind::InlineBoxEnd {
                    node: node(j),
                    padding_end: zero,
                    border_end: zero,
                    margin_end: zero,
                },
                text.len()..text.len(),
                j,
            );
            if j % 3 == 0 {
                push(&mut items, &mut text, j)
            }
        }
        let mut stock = StyledSource::new(&text, &items);
        let mut candidate = generated_k::StyledSource::new(&text, &items);
        let a = draw() % (text.len() + 2);
        let b = draw() % (text.len() + 2);
        let incoming = draw() % 4;
        let wanted = if incoming <= 1 {
            1
        } else if text.get(a..b).is_none() {
            2
        } else {
            0
        };
        assert_eq!(
            engine_k::te_edit_admit(text.as_bytes(), a as u64, b as u64, 1, incoming as u64)
                .unwrap(),
            wanted,
            "seed 29 case {i} {text:?} {a}..{b}"
        );
        if wanted != 0 {
            rejected += 1;
        }
        let mut edges: Vec<_> = text.char_indices().map(|(i, _)| i).collect();
        edges.push(text.len());
        let a = edges[draw() % edges.len()];
        let b = edges[draw() % edges.len()];
        let range = a.min(b)..a.max(b);
        let insert = words[(draw() >> 10) % words.len()];
        let mut bytes = vec![0; text.len() - range.len() + insert.len()];
        assert!(engine_k::te_edit_replace(
            text.as_bytes(),
            insert.as_bytes(),
            range.start as u32,
            range.end as u32,
            &mut bytes
        )
        .unwrap());
        let receipt = EditReceipt {
            range: range.clone(),
            new_text: insert.into(),
            epoch: Epoch(2),
        };
        stock.apply(&receipt);
        candidate.apply(&receipt);
        text.replace_range(range.clone(), insert);
        assert_eq!(bytes, text.as_bytes(), "seed 29 case {i} {receipt:?}");
        candidate.finish(true);
        for span in [0..text.len(), range.start..range.start + insert.len()] {
            let mut reference = Items::default();
            let mut actual = Items::default();
            stock.window(&mut reference, &text, span.clone());
            candidate.window(&mut actual, &text, span.clone());
            // PartialEq would reject every NaN and miss the sign of a
            // zero. Compare raw words first, then all remaining fields.
            assert_eq!(
                reference.items().len(),
                actual.items().len(),
                "seed 29 case {i} {text:?} {receipt:?} {span:?}"
            );
            for (r, k) in reference.iter().zip(actual.iter()) {
                let split = |mut item: crate::items::Item| {
                    let bits = match &mut item.kind {
                        ItemKind::InlineBoxStart { vertical_align, .. }
                        | ItemKind::AtomicInline { vertical_align, .. } => match vertical_align {
                            VerticalAlign::Length(LengthValue::Px(x) | LengthValue::Percent(x)) => {
                                let bits = x.to_bits();
                                *x = 0.;
                                Some(bits)
                            }
                            _ => None,
                        },
                        _ => None,
                    };
                    (item, bits)
                };
                assert_eq!(
                    split(r.clone()),
                    split(k.clone()),
                    "seed 29 case {i} {text:?} {receipt:?} {span:?}"
                );
            }
            assert_eq!(
                reference.text(),
                actual.text(),
                "seed 29 case {i} {text:?} {receipt:?} {span:?}"
            );
            windows += 1;
        }
        n += 1;
    }
    // A real page cut inside a scalar and a different last page.
    let large = "a".repeat(1024 * 1024 - 1) + "🦞z";
    let items = Items::plain(&large);
    let mut candidate = generated_k::StyledSource::new(&large, &items);
    let mut out = Items::default();
    candidate.window(&mut out, &large, 0..large.len());
    assert_eq!(out.text(), large);
    assert_eq!(out.items(), items.items());
    let other = large.replace('z', "x");
    let reason = |f: fn(&str, &Items)| {
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&other, &items)))
            .unwrap_err();
        panic
            .downcast_ref::<&str>()
            .map(|v| v.to_string())
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap()
    };
    let stock = reason(|text, items| {
        StyledSource::new(text, items);
    });
    assert_eq!(stock, "text item differs from source");
    assert_eq!(
        reason(|text, items| {
            generated_k::StyledSource::new(text, items);
        }),
        stock
    );
    // Stock splice operates only on positions. Use sparse positions
    // around 4 GiB without allocating a paragraph of that size.
    extern crate te_edit_source;
    let mut wide = 0;
    for i in 0..1_000_000 {
        let m = (1usize << 32) - 8 + draw() % 16;
        let size = m + 3;
        let mut stock = StyledSource {
            pieces: vec![
                Piece {
                    source: 0..1,
                    style: 1,
                    marker: None,
                },
                Piece {
                    source: m..m,
                    style: 2,
                    marker: Some(ItemKind::Tab),
                },
                Piece {
                    source: m..size,
                    style: usize::MAX,
                    marker: None,
                },
            ],
        };
        let mut k = te_edit_source::host::Session::new(1).unwrap();
        k.create(0).unwrap();
        for (r, original, flat, tag, style) in [
            (0..1, &b"x"[..], &b"x"[..], 0, 1),
            (m..m, b"", b"\t", 6, 2),
            (m..size, b"abc", b"abc", 0, u64::MAX),
        ] {
            assert_eq!(
                k.collect(
                    0,
                    original,
                    flat,
                    r.start as u64,
                    r.end as u64,
                    style,
                    tag,
                    &[0; 10],
                    0,
                    0,
                    size as u64,
                    flat.len() as u64,
                    0
                )
                .unwrap(),
                0,
                "seed 29 wide {i}"
            );
        }
        let a = if i % 3 == 0 { 0 } else { m + draw() % 4 };
        let b = if i % 4 == 0 {
            a
        } else {
            a + draw() % (size - a + 1)
        };
        let insert = words[(draw() >> 8) % words.len()];
        let receipt = EditReceipt {
            range: a..b,
            new_text: insert.into(),
            epoch: Epoch(2),
        };
        stock.apply(&receipt);
        assert!(
            k.stage(0, a as u64, b as u64, insert.len() as u64).unwrap(),
            "seed 29 wide {i} {m} {receipt:?}"
        );
        let limit = (size - (b - a) + insert.len()) as u64;
        let mut row = [0; 20];
        let mut cursor = 0;
        for piece in stock.pieces {
            let end = k.window(0, cursor, 0, limit, limit, &mut row).unwrap();
            assert!(end > 0, "seed 29 wide {i} {m} {receipt:?}");
            let word = |l: usize, h: usize| row[l] as usize | ((row[h] as usize) << 32);
            assert_eq!(
                (word(0, 18)..word(1, 19), word(2, 15), row[3]),
                (
                    piece.source,
                    piece.style,
                    if piece.marker.is_some() { 6 } else { 0 }
                ),
                "seed 29 wide {i} {m} {receipt:?}"
            );
            cursor = end as u32;
        }
        assert_eq!(
            k.window(0, cursor, 0, limit, limit, &mut row).unwrap(),
            0,
            "seed 29 wide {i} {m} {receipt:?}"
        );
        assert!(k.finish(0, true).unwrap());
        wide += 1;
    }
    println!("EDIT_GENERATED {n} {rejected} {windows} {invalid} {wide}");
}
