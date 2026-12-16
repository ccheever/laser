#![allow(unexpected_cfgs, dead_code)]
#[cfg(meter)]
mod memory;
#[path = "adapter/lib.rs"]
mod port;
use exact_layout::*;
use exact_text::{
    items::Items,
    lines::{Exclusions, Settings},
    whitespace,
};
use exact_text_typeset as stock;
use std::{cell::RefCell, hint::black_box, time::Instant};

fn bench() {
    let items = Items::plain("ab\tאבג\r\n\u{200e}x\u{200f}\u{61c} hello, world!");
    let t = [TextStyle {
        white_space: WhiteSpace::Pre,
        ..Default::default()
    }];
    let mut e = stock::EngineTypesetter::new(DeterministicShaper::default());
    let all = stock::lines(&mut e, &items, &t, &Settings::default(), None).unwrap();
    let f = whitespace::phase_one(&items, &t);
    let run = |laser: bool| {
        let now = Instant::now();
        for _ in 0..10000 {
            let lines = black_box(&all);
            let check = if laser {
                port::law(lines, &f, &t, Direction::Ltr)
            } else {
                stock::law(lines, &f, &t, Direction::Ltr)
            };
            black_box(check).unwrap();
        }
        now.elapsed().as_micros()
    };
    #[cfg(meter)]
    {
        for on in [false, true] {
            let peak = memory::peak(|| {
                run(on);
            });
            println!("K={on} peak {peak}");
        }
        return;
    }
    for on in [true, false] {
        run(on);
    }
    for i in 0..7 {
        let (r, k) = if i % 2 == 0 {
            (run(false), run(true))
        } else {
            let k = run(true);
            (run(false), k)
        };
        println!("us {r} {k} {}", run(false));
    }
}
mod audit;
mod generated;
fn main() {
    if !std::env::args().any(|s| s == "bench") { generated::run(); }
    let mut probes = 0;
    audit::missing_styles(|lines, flow, panic| {
        let actual = audit::capture(|| port::law(lines, flow, &[], Direction::Ltr));
        assert_eq!(
            actual,
            panic.map_or(Ok(Ok(())), |s| Err(s.to_owned())),
            "{:?}",
            flow.text
        );
        probes += 1;
    });
    println!("{probes} missing-style outcomes matched");
    unicode();
    long_lines();
    let mut cases = 0;
    audit::cases(|v, f, t| {
        assert_eq!(
            stock::law(v, f, t, Direction::Ltr),
            port::law(v, f, t, Direction::Ltr)
        );
        cases += 1;
    });
    println!("{cases} audit records matched");
    cancellation();
    use port::Typesetter as _;
    use stock::Typesetter as _;
    let mut seed = 0x7139713au32;
    let mut a = stock::EngineTypesetter::new(DeterministicShaper::default());
    let mut b = port::EngineTypesetter::new(DeterministicShaper::default());
    let mut compared = 0;
    let mut callbacks = 0;
    let mut laws = 0;
    let mut refused = 0;
    let mut paragraphs = 0;
    for trial in 0..512 {
        paragraphs += 1;
        let mut text = String::new();
        for _ in 0..trial % 43 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let chars = [
                ' ', 'a', 'b', '\r', '\n', '\t', 'é', '\u{ad}', '\u{61c}', 'ה', '\u{200e}',
                '\u{200f}', '\u{200b}', '\u{0301}', '中', '🌅', '\'', '\\',
            ];
            text.push(chars[(seed as usize >> 9) % chars.len()]);
        }
        let items = Items::plain(&text);
        let mut style = TextStyle {
            white_space: [
                WhiteSpace::Normal,
                WhiteSpace::Pre,
                WhiteSpace::PreWrap,
                WhiteSpace::PreLine,
                WhiteSpace::BreakSpaces,
                WhiteSpace::Nowrap,
            ][trial % 6],
            ..Default::default()
        };
        style.properties_mut().indent.amount = match trial % 9 {
            1 => LengthValue::Percent(0.25),
            2 => LengthValue::Px(7.25),
            3 => LengthValue::AuthoredPercent(AuthoredPercentage::from_basis_points(2751)),
            4 => LengthValue::Percent(-0.33),
            5 => LengthValue::Px(f32::NAN),
            _ => LengthValue::Px(0.),
        };
        if trial % 19 == 0 {
            style.properties_mut().transform.case = TextCase::Uppercase;
        }
        let t = [style];
        let mut s = Settings {
            width: LayoutUnit::from_raw((seed % 12000 + 1) as i32),
            direction: if seed % 3 == 0 {
                Direction::Rtl
            } else {
                Direction::Ltr
            },
            ..Default::default()
        };
        let left = a.paragraph(&items, &t, &s);
        let right = b.paragraph(&items, &t, &s);
        assert_eq!(
            left.as_ref().err().map(|e| e.0),
            right.as_ref().err().map(|e| e.0)
        );
        let (Ok(mut left), Ok(mut right)) = (left, right) else {
            refused += 1;
            continue;
        };
        let log = RefCell::new(Vec::new());
        let available = std::cell::Cell::new(s.width);
        let band = |y: LayoutUnit, h: LayoutUnit| {
            assert!(log.borrow().len() < 1024, "no progress on trial {trial}");
            log.borrow_mut().push((y, h));
            let inset = if y.raw() < 2048 { 12 } else { 0 };
            vec![(LayoutUnit::from_raw(inset), available.get())]
        };
        let ex: Option<&Exclusions> = if trial % 4 == 0 { Some(&band) } else { None };
        let old = left.next_line(ex).unwrap();
        let expected = log.take();
        assert_eq!(right.next_line(ex).unwrap(), old);
        assert_eq!(log.take(), expected);
        callbacks += expected.len();
        s.width = LayoutUnit::from_raw(2048 + trial as i32 * 12);
        available.set(s.width);
        left.rewind(&s);
        right.rewind(&s);
        let mut all = stock::rest(&mut *left, ex).unwrap();
        let trace = log.take();
        assert_eq!(port::rest(&mut *right, ex).unwrap(), all);
        assert_eq!(log.take(), trace);
        callbacks += trace.len();
        compared += all.len() + 1;
        let flow = whitespace::phase_one(&items, &t);
        let mut compare = |lines: &[_]| {
            let rust = stock::law(lines, &flow, &t, s.direction);
            let laser = port::law(lines, &flow, &t, s.direction);
            assert_eq!(rust, laser, "{text:?}");
            laws += 1;
        };
        compare(&all);
        if let Some(l) = all.first_mut() {
            if !l.glyphs.is_empty() {
                let j = seed as usize % l.glyphs.len();
                match trial % 4 {
                    0 => {
                        l.glyphs.remove(j);
                    }
                    1 => l.glyphs[j].source.end += 1,
                    2 => l.glyphs.insert(j, l.glyphs[j].clone()),
                    _ => l.glyphs[j].glyph.cluster = l.bytes.end as u32,
                }
            } else {
                l.forced = !l.forced;
            }
            compare(&all);
        }
    }
    println!("{paragraphs} paragraphs, {refused} refusals, {compared} first or rewound line comparisons, {callbacks} exclusion calls, {laws} law comparisons");
    if std::env::args().any(|s| s == "bench") {
        bench();
    }
}

// The engine can wait indefinitely for an opening. Compare a long blocked
// prefix followed by an opening, then cancel two readers in opposite order.
fn cancellation() {
    use port::Typesetter as _;
    use std::rc::Rc;
    use stock::Typesetter as _;
    let items = Items::plain("unbreakable text followed by several words");
    let t = [TextStyle::default()];
    let s = Settings {
        width: LayoutUnit::from_raw(3200),
        ..Default::default()
    };
    let mut a = stock::EngineTypesetter::new(DeterministicShaper::default());
    let mut b = port::EngineTypesetter::new(DeterministicShaper::default());
    let mut left = a.paragraph(&items, &t, &s).unwrap();
    let mut right = b.paragraph(&items, &t, &s).unwrap();
    let other_left = a.paragraph(&items, &t, &s).unwrap();
    let other_right = b.paragraph(&items, &t, &s).unwrap();
    assert_eq!((Rc::strong_count(&a.0), Rc::strong_count(&b.0)), (3, 3));
    drop(other_left);
    drop(other_right);
    let log = RefCell::new(Vec::new());
    let band = |y: LayoutUnit, h: LayoutUnit| {
        let mut calls = log.borrow_mut();
        calls.push((y, h));
        assert!(calls.len() < 128);
        let right = if calls.len() <= 64 {
            LayoutUnit::from_raw(8)
        } else {
            s.width
        };
        vec![(LayoutUnit::ZERO, right)]
    };
    let line = left.next_line(Some(&band)).unwrap();
    let expected = log.take();
    assert!(expected.len() >= 65);
    assert_eq!(right.next_line(Some(&band)).unwrap(), line);
    assert_eq!(log.take(), expected);
    drop(right);
    drop(left);
    assert_eq!((Rc::strong_count(&a.0), Rc::strong_count(&b.0)), (1, 1));
    println!(
        "2 reader cancellations and {} blocked-band callbacks matched",
        expected.len()
    );
}

// Record the actual host diagnostic as well as the expectation from
// rustc 1.100.1. An older host must still pass the pinned K fixtures.
fn unicode() {
    let t = [TextStyle {
        white_space: WhiteSpace::Pre,
        ..Default::default()
    }];
    let mut engine = stock::EngineTypesetter::new(DeterministicShaper::default());
    let mut changes = 0;
    for (c, quoted) in [
        ('\u{115f}', r"'\u{115f}'"),
        ('\u{1160}', r"'\u{1160}'"),
        ('\u{3164}', r"'\u{3164}'"),
        ('\u{ffa0}', r"'\u{ffa0}'"),
        ('\u{ff9e}', "'\u{ff9e}'"),
        ('\u{ff9f}', "'\u{ff9f}'"),
        ('\u{558}', "'\u{558}'"),
    ] {
        let items = Items::plain(&c.to_string());
        let f = whitespace::phase_one(&items, &t);
        let mut lines = stock::lines(&mut engine, &items, &t, &Settings::default(), None).unwrap();
        lines[0].glyphs.clear();
        let expected = Err(format!("line 0 has no glyph for {quoted} at 0"));
        let host = stock::law(&lines, &f, &t, Direction::Ltr);
        if host != expected {
            assert_ne!(
                char::UNICODE_VERSION,
                (18, 0, 0),
                "U+{:04X}: {host:?}",
                c as u32
            );
            println!(
                "U+{:04X} differs from pinned Unicode on this host: {host:?}",
                c as u32
            );
            changes += 1;
        }
        assert_eq!(port::law(&lines, &f, &t, Direction::Ltr), expected);
    }
    println!(
        "7 pinned diagnostic checks, {changes} host differences, Rust Unicode {:?}",
        char::UNICODE_VERSION
    );
}

fn long_lines() {
    let mut engine = stock::EngineTypesetter::new(DeterministicShaper::default());
    let t = [TextStyle {
        white_space: WhiteSpace::Pre,
        ..Default::default()
    }];
    for (letter, n) in [("א", 20000), ("א", 60000), ("a", 20000)] {
        let i = Items::plain(&letter.repeat(n));
        let f = whitespace::phase_one(&i, &t);
        let v = stock::lines(&mut engine, &i, &t, &Settings::default(), None).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].glyphs.len(), n);
        if letter == "א" {
            assert!(v[0].glyphs[0].source.start > v[0].glyphs[n - 1].source.start);
        }
        let start = Instant::now();
        stock::law(&v, &f, &t, Direction::Ltr).unwrap();
        let rust = start.elapsed();
        let start = Instant::now();
        port::law(&v, &f, &t, Direction::Ltr).unwrap();
        let k = start.elapsed();
        println!("{n} {letter} glyphs matched");
        if std::env::args().any(|s| s == "bench") {
            println!(
                "law microseconds Rust {} K {}",
                rust.as_micros(),
                k.as_micros()
            );
        }
    }
}
