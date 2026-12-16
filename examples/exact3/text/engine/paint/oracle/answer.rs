// This module exists only in the second, private comparison build.
use super::*;

fn compare(p: &Prepared, b: BreakPoint, available: f64) {
    for sync in [false, true] {
        // Both jobs borrow exactly the same preparation. Their output owners
        // stay alive together so two allocations cannot reuse an address.
        let mut rust = stock::paint::answer(p.as_ref(), b, available, sync);
        engine_k::PAINT_TRACE.lock().unwrap().clear();
        paint::te_ink::PAINT_TRACE.lock().unwrap().clear();
        let candidate = paint::answer(p.as_ref(), b, available, sync, None);
        assert_eq!(candidate.0, rust.0, "line at {} sync={sync}", b.byte());
        assert_eq!(candidate.1.to_bits(), rust.1.to_bits());
        assert_eq!(candidate.2, rust.2, "poll count");
        let mut calls = engine_k::PAINT_TRACE.lock().unwrap().clone();
        calls.extend(paint::te_ink::PAINT_TRACE.lock().unwrap().iter().copied());
        // Empty Vecs can share a dangling pointer. Only a real glyph
        // allocation supplies an independent ownership witness.
        if candidate.0.glyphs.is_empty() {
            continue;
        }
        let accepted = |line: &Line| {
            line.glyphs.as_ptr() as usize == paint::SEALED.load(std::sync::atomic::Ordering::SeqCst)
        };
        assert!(accepted(&candidate.0));
        static TESTED: std::sync::Mutex<std::collections::BTreeSet<&'static str>> =
            std::sync::Mutex::new(std::collections::BTreeSet::new());
        for name in calls {
            if !TESTED.lock().unwrap().insert(name) {
                continue;
            }
            engine_k::PAINT_TRACE.lock().unwrap().clear();
            paint::te_ink::PAINT_TRACE.lock().unwrap().clear();
            let stock_owner = rust.0.glyphs.as_ptr();
            let mut answer =
                paint::answer(p.as_ref(), b, available, sync, Some((name, &mut rust.0)));
            assert_eq!(answer.0, candidate.0);
            assert_eq!(answer.0.glyphs.as_ptr(), stock_owner);
            assert!(!accepted(&answer.0), "stock line escaped at {name}");
            assert!(accepted(&rust.0));
            core::mem::swap(&mut answer.0, &mut rust.0);
            eprintln!("stock line refused {name}");
        }
        eprintln!("paired line {} {sync}", b.byte());
    }
}

#[test]
fn te_paint_answer() {
    for text in [
        "alpha beta",
        "ab\u{ad}cd",
        "ab\u{ad} cd",
        "   X     XXX",
        "אב a\tב",
    ] {
        for white_space in [WhiteSpace::Normal, WhiteSpace::BreakSpaces] {
            for text_align in [TextAlign::Start, TextAlign::Justify] {
                let p = Prepared::new(
                    &Items::plain(text),
                    &[TextStyle {
                        white_space,
                        text_align,
                        ..Default::default()
                    }],
                    Settings::default(),
                    &mut DeterministicShaper { em: 1. },
                )
                .unwrap();
                for &b in p.breaks.iter() {
                    if b.byte() > 0 {
                        compare(&p, b, 9.125);
                    }
                }
            }
        }
    }
    for paint_only in [false, true] {
        let mut items = Items::default();
        let node = |index| NodeKey {
            index,
            generation: 0,
        };
        let z = LayoutUnit::ZERO;
        for index in 0..2 {
            items.push(
                ItemKind::InlineBoxStart {
                    node: node(index),
                    direction: Direction::Rtl,
                    continuation: false,
                    padding_start: z,
                    border_start: z,
                    margin_start: z,
                    vertical_align: VerticalAlign::Sub,
                    paint_only,
                },
                0..0,
                0,
            );
        }
        items.push_text("X Y ", 0, 0);
        for index in (0..2).rev() {
            items.push(
                ItemKind::InlineBoxEnd {
                    node: node(index),
                    padding_end: z,
                    border_end: z,
                    margin_end: z,
                },
                4..4,
                0,
            );
        }
        items.push(
            ItemKind::AtomicInline {
                node: node(3),
                width: z,
                height: z,
                baseline: z,
                vertical_align: VerticalAlign::Baseline,
                out_of_flow: false,
            },
            4..5,
            0,
        );
        let p = Prepared::new(
            &items,
            &[TextStyle::default()],
            Settings {
                direction: Direction::Rtl,
                ..Default::default()
            },
            &mut DeterministicShaper { em: 1. },
        )
        .unwrap();
        compare(&p, *p.breaks.last().unwrap(), 100.);
    }
    let mut items = Items::plain("X\u{ad}");
    for index in 0..4 {
        items.push(
            ItemKind::AtomicInline {
                node: NodeKey {
                    index,
                    generation: 0,
                },
                width: LayoutUnit::ZERO,
                height: LayoutUnit::ZERO,
                baseline: LayoutUnit::ZERO,
                vertical_align: VerticalAlign::Baseline,
                out_of_flow: true,
            },
            3..4,
            0,
        );
    }
    items.push_text("Y", 4, 0);
    let p = Prepared::new(
        &items,
        &[TextStyle::default()],
        Settings::default(),
        &mut DeterministicShaper { em: 1. },
    )
    .unwrap();
    for &b in p.breaks.iter() {
        compare(&p, b, 100.);
    }
}
