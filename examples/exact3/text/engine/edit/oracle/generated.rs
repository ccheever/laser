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
        let align = match i % 6 {
            0 => VerticalAlign::Sub,
            1 => VerticalAlign::Middle,
            2 => VerticalAlign::Length(LengthValue::Percent(-0.0)),
            3 => VerticalAlign::Length(LengthValue::Px(4.5)),
            4 => VerticalAlign::Length(LengthValue::AuthoredPercent("12.75".parse().unwrap())),
            _ => VerticalAlign::Baseline,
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
            assert_eq!(
                reference.items(),
                actual.items(),
                "seed 29 case {i} {text:?} {receipt:?} {span:?}"
            );
            assert_eq!(
                reference.text(),
                actual.text(),
                "seed 29 case {i} {text:?} {receipt:?} {span:?}"
            );
            windows += 1;
        }
        n += 1;
    }
    println!("EDIT_GENERATED {n} {rejected} {windows} {invalid}");
}
