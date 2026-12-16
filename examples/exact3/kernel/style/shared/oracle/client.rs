use exact_kernel_style::{
    style::{scale, BoxShadows, TextShadow},
    StyleId, StyleProps, StyleValue,
};
use laser_style as k;

fn evaluate(expr: &str) -> bool {
    let mut results = [0; 5];
    let linked = k::ks_scale_all(expr.as_bytes(), &mut results).unwrap();
    for (i, (name, col)) in scale::COLUMNS.iter().enumerate() {
        let result = scale::evaluate(expr, *col);
        if result.is_none() {
            assert!(
                linked.status != 0 && linked.column == i as u32,
                "{expr:?} first failure {name}, K {} at {} in {}",
                linked.status,
                linked.at,
                linked.column
            );
            return false;
        }
        assert!(
            linked.column > i as u32,
            "{expr:?} K error {} at {} in {name}",
            linked.status,
            linked.at
        );
        assert_eq!(
            results[i],
            result.unwrap().to_bits(),
            "{expr:?} column {name}"
        );
    }
    assert_eq!(linked.status, 0, "{expr:?}");
    true
}

fn shadow(kind: u32, text: &str) -> bool {
    let original = if kind == 1 {
        BoxShadows::check(text).map(|v| v.css())
    } else {
        TextShadow::check(text).map(|v| v.css())
    };
    let mut rows = [0; 80];
    let result = k::ks_shadow_link(kind, text.as_bytes(), &mut rows).unwrap();
    assert_eq!(
        result.status == 0,
        original.is_ok(),
        "shadow {kind} {text:?}, K {} vs {original:?}",
        result.status
    );
    match original {
        Ok(css) => {
            let mut out = vec![0; css.len()];
            assert_eq!(
                k::ks_shadow_css(result, &rows, text.as_bytes(), &mut out).unwrap(),
                css.len() as u64,
                "{text:?}"
            );
            assert_eq!(out, css.as_bytes(), "{text:?}");
            true
        }
        Err(reason) => {
            let mut out = vec![0; reason.len()];
            assert_eq!(
                k::ks_shadow_reason(result.status, &mut out).unwrap(),
                reason.len() as u64,
                "{text:?}"
            );
            assert_eq!(out, reason.as_bytes(), "{text:?}");
            false
        }
    }
}

fn style(id: StyleId, s: &str) -> bool {
    let mut row = StyleProps::default();
    let original = row.set_dynamic(id, &StyleValue::Text(s.into()));
    let value = k::KsStyleValue {
        tag: 1,
        ..Default::default()
    };
    let mut motion = [0.; 1305];
    let result = k::ks_style_validate(id.bit(), &value, s.as_bytes(), true, &mut motion).unwrap();
    assert_eq!(
        result.status == 0,
        original.is_ok(),
        "{id:?} {s:?}, K {} detail {} vs {original:?}",
        result.status,
        result.detail
    );
    assert_eq!(result.style, id.bit());
    if original.is_ok() {
        let mut buffer = [0; 256];
        let n = k::ks_style_css(&result, s.as_bytes(), &mut buffer).unwrap();
        assert!(n > 0 && n <= buffer.len() as u64, "{s:?}");
        let written = std::str::from_utf8(&buffer[..n as usize]).unwrap();
        let mut decoded = StyleProps::default();
        decoded
            .set_dynamic(id, &StyleValue::Text(written.into()))
            .unwrap_or_else(|e| panic!("{s:?} rendered as {written:?}: {e:?}"));
        assert_eq!(row.get(id), decoded.get(id), "{s:?} -> {written:?}");
    }
    original.is_ok()
}

fn main() {
    let mut seed = 0x517a30e5u32;
    let mut passed = [0usize; 4];
    let mut total = 0;
    for expr in [
        "calc(space.xs * 2 + 1px)",
        "calc(space.xs * 6000000)",
        "calc(space.md / 2)",
        "calc(33554432px)",
        "calc(2px/0)",
        "clamp(2px, 1ch, 3px)",
        "min(3pt,1pc,1in)",
        "calc(2px / 3px)",
        "calc(1px + 2px * 3)",
        "calc(space.sm + 2ch)",
        "calc(space.xs + 1mm)",
        "calc(2 * (space.sm + space.xs))",
    ] {
        evaluate(expr);
    }
    for n in [31, 32, 33] {
        evaluate(&format!("{}1px{}", "calc(".repeat(n), ")".repeat(n)));
        evaluate(&format!("calc({}1px)", "1px + ".repeat(n - 1)));
    }
    for (id, s) in [
        (StyleId::Animation, "fade 1s linear"),
        (StyleId::ExitAnimation, "fade 1s paused"),
        (StyleId::TextColor, "light-dark(red, blue)"),
        (StyleId::Width, "1.5em"),
        (StyleId::Display, "flex"),
        (StyleId::Width, "calc(1in / 2 + 1ch)"),
        (StyleId::Height, "calc(1px - 2px)"),
        (StyleId::MarginTop, "max(2pt, 3px)"),
        (StyleId::MarginLeft, "-12cqi"),
        (StyleId::Width, "env(safe-area-inset-left)"),
        (StyleId::Width, "env(unknown)"),
        (StyleId::Width, "-23cqb"),
        (StyleId::FontSize, "1.2em"),
        (StyleId::FontSize, "12px"),
        (StyleId::FontSize, "2ch"),
        (StyleId::FontSize, "-2em"),
        (StyleId::LineHeight, "1rem"),
        (StyleId::ZIndex, "-002"),
        (StyleId::BoxShadow, "0 2px blue"),
        (StyleId::TextShadow, "0 2px"),
    ] {
        style(id, s);
    }
    for n in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let a = seed % 10000;
        let b = seed.rotate_left(11) % 60 + 1;
        let base = scale::names().nth(seed as usize % 9).unwrap();
        let expr = match (seed >> 21) % 10 {
            0 => format!("calc({base} * {b} + {a}px)"),
            1 => format!("min({a}px, max({base}, {b}lh))"),
            2 => format!("clamp({b}px, {base}, {a}px)"),
            3 => format!("calc({a}px/{b})"),
            4 => format!("calc({a}px * {base})"),
            5 => format!("calc({b} * ({base} - {a}ch))"),
            6 => format!("calc({a}px + {b})"),
            7 => format!("calc({a}px+ {b}px)"),
            8 => format!("calc({base} * {a}0000)"),
            _ => format!("calc({a}px + {b}px * 2)"),
        };
        passed[0] += evaluate(&expr) as usize;
        for kind in 1..=2 {
            let t = match (seed >> 16) % 7 {
                0 => format!("0 {a}px -{b}px red"),
                1 => format!("#{seed:08x} {b}px -{a}px"),
                2 => format!("{a}px {b}px"),
                3 => format!("inset {a}px {b}px red"),
                4 => format!("#{seed:08x} 0 {b}px, blue {a}px 0"),
                5 => format!("{b}px {a}px light-dark(red, blue)"),
                _ => format!("{b}px nonsense{a}"),
            };
            passed[kind as usize] += shadow(kind, &t) as usize;
        }
        let (id, text) = match seed % 9 {
            0 => (StyleId::TextColor, format!("#{seed:08x}")),
            1 => (StyleId::Width, format!("-{b}px")),
            2 => (StyleId::Height, format!("{b}%")),
            3 => (StyleId::MarginLeft, format!("-{a}px")),
            4 => (StyleId::Animation, format!("go{b} {a}ms linear")),
            5 => (StyleId::TextColor, format!("#bad{a}!")),
            6 => (StyleId::Width, format!("{a}px")),
            7 => (StyleId::ExitAnimation, format!("x{a} {b}s paused")),
            _ => (StyleId::Transition, format!("opacity {b}ms")),
        };
        passed[3] += style(id, &text) as usize;
        total = n + 1;
    }
    println!("{total} {passed:?}");
}
