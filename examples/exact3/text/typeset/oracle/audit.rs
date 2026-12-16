// Shared by the stock recorder and the live adapter comparison.
use exact_layout::*;
use exact_text::{
    items::{Flow, ItemKind, Items},
    lines::{Line, Settings},
    whitespace,
};
use exact_text_typeset as stock;

pub fn cases(mut compare: impl FnMut(&[Line], &Flow, &[TextStyle])) {
    let mut engine = stock::EngineTypesetter::new(DeterministicShaper::default());
    let settings = Settings {
        width: LayoutUnit::from_raw(640000),
        ..Default::default()
    };
    let normal = [TextStyle::default()];
    let pre = [TextStyle {
        white_space: WhiteSpace::Pre,
        ..Default::default()
    }];
    let offer = Settings {
        width: LayoutUnit::from_raw(64000),
        ..Default::default()
    };
    for (text, mode) in [
        ("\nab", WhiteSpace::Pre),
        ("\n\nab", WhiteSpace::PreWrap),
        ("\nab", WhiteSpace::PreLine),
    ] {
        let items = Items::plain(text);
        let styles = [TextStyle {
            white_space: mode,
            ..Default::default()
        }];
        let f = whitespace::phase_one(&items, &styles);
        let mut lines = stock::lines(&mut engine, &items, &styles, &offer, None).unwrap();
        stock::law(&lines, &f, &styles, Direction::Ltr).unwrap();
        compare(&lines, &f, &styles);
        let mut first = lines.remove(0);
        let next = &mut lines[0];
        next.bytes.start = first.bytes.start;
        next.source.start = first.source.start;
        first.text_ranges.append(&mut next.text_ranges);
        next.text_ranges = first.text_ranges;
        let forced = mode == WhiteSpace::PreWrap;
        assert_eq!(
            stock::law(&lines, &f, &styles, Direction::Ltr),
            Err(format!(
                "line 0 is forced: {forced}, and its hard breaks say otherwise"
            ))
        );
        compare(&lines, &f, &styles);
    }

    // The public builder accepts independent source origins for adjacent runs.
    for start in 0..=3 {
        let mut i = Items::default();
        i.push_text("a\n", 0, 0);
        i.push_text("b", start, 0);
        let f = whitespace::phase_one(&i, &pre);
        let lines = stock::lines(&mut engine, &i, &pre, &offer, None).unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].source.end, 2);
        assert_eq!(lines[1].source, start..start + 1);
        let result = stock::law(&lines, &f, &pre, Direction::Ltr);
        if start < 2 {
            let src = &lines[1].source;
            assert_eq!(
                result,
                Err(format!(
                    "line 1 has source {src:?} where its cells' is {src:?}"
                ))
            );
        } else {
            result.unwrap();
        }
        compare(&lines, &f, &pre);
    }

    let items = Items::plain("e\u{301}");
    let flow = whitespace::phase_one(&items, &pre);
    let lines = stock::lines(&mut engine, &items, &pre, &offer, None).unwrap();
    for delta in -3i32..=3 {
        let mut v = lines.clone();
        let first = &v[0].glyphs[0];
        let pen = first.inline.raw() + (first.glyph.advance * 64.) as i32;
        assert_eq!(pen, 1024);
        let mut next = first.clone();
        next.inline = LayoutUnit::from_raw(pen + delta);
        v[0].glyphs.insert(1, next);
        assert_eq!(
            stock::law(&v, &flow, &pre, Direction::Ltr).is_ok(),
            delta.abs() <= 2
        );
        compare(&v, &flow, &pre);
    }

    let mut make =
        |i: &Items, t: &[TextStyle]| stock::lines(&mut engine, i, t, &settings, None).unwrap();
    let high = 1usize << 32;
    for (text, t, edits) in [("ab cd", &normal, 0..6), ("a\tb", &pre, 6..10)] {
        let i = Items::plain(text);
        let f = whitespace::phase_one(&i, t);
        let lines = make(&i, t);
        for edit in edits {
            let mut v = lines.clone();
            let l = &mut v[0];
            match edit {
                0 => l.bytes.end += high,
                1 => l.bytes.start += high,
                2 => l.source.end += high,
                3 => l.source.start += high,
                4 => l.glyphs[0].source.end += high,
                5 => l.glyphs[0].source.start += high,
                6 => l.text_ranges[0].glyphs_before += high,
                7 => l.text_ranges[0].byte += high,
                8 => l.text_ranges[0].range.source.start += high,
                _ => l.text_ranges[0].range.source.end += high,
            }
            assert!(stock::law(&v, &f, t, Direction::Ltr).is_err());
            compare(&v, &f, t);
        }
    }
    // A range's full byte is both its sort key and a diagnostic operand.
    let i = Items::plain("a\t\tb");
    let f = whitespace::phase_one(&i, &pre);
    let mut v = make(&i, &pre);
    v[0].text_ranges[0].byte = usize::MAX;
    v[0].text_ranges[0].range.position.x = LayoutUnit::MAX;
    compare(&v, &f, &pre);
    let mut v = make(&i, &pre);
    let ranges = &mut v[0].text_ranges;
    ranges[0].byte = high;
    ranges[1].byte = 1;
    ranges[1].range.source = ranges[0].range.source.clone();
    assert_eq!(
        stock::law(&v, &f, &pre, Direction::Ltr),
        Err("line 0 has an invalid text range for byte 2".into())
    );
    compare(&v, &f, &pre);

    // Preserve valid bytes, source and final-cell flag while moving a
    // hard break inside a line. Only the interior scan can detect it.
    let i = Items::plain("a\nb");
    let f = whitespace::phase_one(&i, &pre);
    let mut v = make(&i, &pre);
    v.truncate(1);
    v[0].bytes.end = 3;
    v[0].source.end = 3;
    v[0].forced = false;
    let error = stock::law(&v, &f, &pre, Direction::Ltr).unwrap_err();
    assert!(error.contains("hard breaks"), "{error}");
    compare(&v, &f, &pre);

    let i = Items::plain("ab");
    compare(&make(&i, &normal), &whitespace::phase_one(&i, &normal), &[]);
    for text in ["\u{9f}", "\u{2060}", "\u{fb1d}a", "ab", "a\tb", "a\t\tb"] {
        let i = Items::plain(text);
        let f = whitespace::phase_one(&i, &pre);
        let mut v = make(&i, &pre);
        let l = &mut v[0];
        match text {
            "ab" => l.baseline = LayoutUnit::from_raw(-1),
            "a\tb" => {
                l.shifted_baselines = true;
                l.text_ranges[0].range.position.y = LayoutUnit::MAX;
            }
            "a\t\tb" => {
                let first = &mut l.text_ranges[0];
                first.range.width = LayoutUnit::MAX;
                first.advance = LayoutUnit::MAX;
                let next = &mut l.text_ranges[1];
                next.range.position.x = LayoutUnit::MAX;
                next.gap = LayoutUnit::ZERO;
            }
            "\u{fb1d}a" => l.glyphs.sort_by_key(|g| std::cmp::Reverse(g.source.start)),
            _ => l.glyphs.clear(),
        }
        stock::law(&v, &f, &pre, Direction::Ltr).unwrap();
        compare(&v, &f, &pre);
    }
    let z = LayoutUnit::ZERO;
    let node = NodeKey::default();
    let mut boxed = Items::default();
    boxed.push(
        ItemKind::InlineBoxStart {
            node,
            direction: Direction::Ltr,
            continuation: false,
            padding_start: z,
            border_start: z,
            margin_start: z,
            vertical_align: VerticalAlign::Baseline,
            paint_only: false,
        },
        0..0,
        0,
    );
    boxed.push_text(" a", 0, 0);
    boxed.push(
        ItemKind::InlineBoxEnd {
            node,
            padding_end: z,
            border_end: z,
            margin_end: z,
        },
        2..2,
        0,
    );
    let f = whitespace::phase_one(&boxed, &pre);
    let v = make(&boxed, &pre);
    assert!(!f.edges.is_empty() && v[0].glyphs.iter().any(|g| g.source.start == 0));
    stock::law(&v, &f, &normal, Direction::Ltr).unwrap();
    compare(&v, &f, &normal);
    for kind in [
        ItemKind::AtomicInline {
            node,
            width: z,
            height: z,
            baseline: z,
            vertical_align: VerticalAlign::Baseline,
            out_of_flow: false,
        },
        ItemKind::EmptyInline { decorated: true },
    ] {
        let mut i = Items::default();
        i.push(kind, 0..1, 0);
        i.push_text("a", 1, 0);
        let f = whitespace::phase_one(&i, &normal);
        let v = make(&i, &normal);
        stock::law(&v, &f, &normal, Direction::Ltr).unwrap();
        compare(&v, &f, &normal);
    }
}

// The missing-style outcome is a panic only when Rust reaches a mode
// lookup. Keep it distinct from both ordinary law errors and success.
pub fn missing_styles(mut observe: impl FnMut(&[Line], &Flow, Option<&str>)) {
    let mut engine = stock::EngineTypesetter::new(DeterministicShaper::default());
    for (text, space, width, panics) in [
        (" ab", WhiteSpace::Normal, 640000, true),
        ("ab ", WhiteSpace::Normal, 640000, true),
        ("ab\n", WhiteSpace::Normal, 640000, true),
        (" a", WhiteSpace::Pre, 64, true),
        ("a b", WhiteSpace::Normal, 640000, false),
    ] {
        let i = Items::plain(text);
        let t = [TextStyle {
            white_space: space,
            ..Default::default()
        }];
        let settings = Settings {
            width: LayoutUnit::from_raw(width),
            ..Default::default()
        };
        let v = stock::lines(&mut engine, &i, &t, &settings, None).unwrap();
        let f = whitespace::phase_one(&i, &t);
        let result = capture(|| stock::law(&v, &f, &[], Direction::Ltr));
        assert_eq!(result.is_err(), panics, "{text:?}");
        if let Ok(r) = &result {
            assert!(r.is_ok());
        }
        observe(&v, &f, result.as_ref().err().map(String::as_str));
    }
}

pub fn capture(f: impl FnOnce() -> Result<(), String>) -> Result<Result<(), String>, String> {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    std::panic::set_hook(hook);
    result.map_err(|p| {
        let message = p
            .downcast_ref::<String>()
            .expect("expected Rust bounds panic");
        assert!(message.starts_with("index out of bounds:"), "{message}");
        message.clone()
    })
}
