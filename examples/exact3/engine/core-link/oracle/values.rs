use exact_core_layout::templates::{Breadth as B, Track as T};
use exact_kernel_style::style::grid::{GridLine, GridPlacement};
fn breadth(b: B) -> [u32; 2] {
    match b {
        B::Auto => [0, 0],
        B::MinContent => [1, 0],
        B::MaxContent => [2, 0],
        B::Px(v) => [3, v.to_bits()],
        B::Rem(v) => [4, v.to_bits()],
        B::Percent(v) => [5, v as u32],
        B::Fr(v) => [6, v.to_bits()],
        B::FitPx(v) => [7, v.to_bits()],
        B::FitRem(v) => [8, v.to_bits()],
        B::FitPercent(v) => [9, v as u32],
    }
}
pub fn record(t: T) -> [u32; 5] {
    let (mode, lo, hi) = match t {
        T::Size(a) => (0, a, None),
        T::MinMax(a, b) => (1, a, Some(b)),
        T::AutoFill(a, b) => (2, a, b),
        T::AutoFit(a, b) => (3, a, b),
    };
    let [a, b] = breadth(lo);
    let [c, d] = hi.map(breadth).unwrap_or([10, 0]);
    [mode, a, b, c, d]
}
fn line(l: GridLine) -> [u32; 2] {
    match l {
        GridLine::Auto => [0, 0],
        GridLine::Line(n) => [1, n as u16 as u32],
        GridLine::Span(n) => [2, n as u32],
        GridLine::NamedLine(..) => [3, 0],
        GridLine::NamedSpan(..) => [4, 0],
    }
}
pub fn cases() {
    for scale in [64u32, 100] {
        for n in [
            0.0,
            -0.0,
            0.125,
            0.01,
            -0.01,
            0.03125,
            -7.5,
            -12.34,
            12.341,
            1.0 / 3.0,
            1e20,
            1e-30,
            -33554432.0,
            33554432.0,
            -21474836.0,
            21474836.0,
            33554430.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
            f32::from_bits(1),
        ] {
            let answer = probes::units(n, scale.into()).map(|i| i as u32);
            println!(
                "{}",
                serde_json::json!(["units", n.to_bits(), scale, answer])
            );
        }
    }
    for s in [
        "auto",
        "1",
        "-1",
        "span 2",
        "auto / span 3",
        "1 / -2",
        "-10/5",
        "header",
        "span sidebar / 2",
        "2 / last",
        "3/ span 12",
        "32767 / -32768",
        "span 13 / 4",
        "SPAN 4 / AUTO",
    ] {
        let Some(p) = GridPlacement::parse(s) else {
            assert_eq!(probes::placement(s), None);
            println!("{}", serde_json::json!(["placement", [5, 0], [5, 0], null]));
            continue;
        };
        println!(
            "{}",
            serde_json::json!([
                "placement",
                line(p.start),
                line(p.end),
                probes::placement(s)
            ])
        );
    }
    for s in [
        "none",
        "-0px",
        "-0%",
        "-0rem",
        "-0fr",
        "minmax(-0px, 1fr)",
        "fit-content(-0px)",
        "repeat(4095, 1fr) repeat(2, 1px)",
        "repeat(4096, 1fr) repeat(auto-fit, 1px)",
        "nona",
        "min-contEntX",
        "minmaxx(1px,2px)",
        "repeatX2, 1fr)",
        "xalc(2px)",
        "calc(0px)",
        "calc(",
        "repeat(4096, 1fr) 0",
        "repeat(auto-fill, 1fr) repeat(auto-fit, 2px)",
        "auto min-content max-content",
        "10px 1fr",
        "0",
        "2rem",
        "25%",
        "1.23%",
        "1.234%",
        "1.5fr",
        "minmax(0, 1fr)",
        "fit-content(4px) fit-content(1rem) fit-content(10%)",
        "repeat(3, minmax(20px,1fr) 5px)",
        "repeat(auto-fit, 40px)",
        "repeat(auto-fill, minmax(12px,1fr))",
        "[start] 30px [end]",
        "calc(2px + 1%)",
        "repeat(0, 17660.803px auto)",
        "repeat(0, bad)",
        "repeat(1, )",
        "repeat(4095, 1px) 2px",
        "repeat(4096, 4rem)",
        "repeat(4097, 4rem)",
        "repeat(2049, 1px 1fr)",
        "repeat(2, 2rem) repeat(3, 20%)",
        "minmax(min(100%, 20px), 1fr)",
    ] {
        let parsed = exact_kernel_style::style::GridTracks::parse(s);
        let css = parsed.as_ref().map(|t| t.css()).unwrap_or(s);
        let result = if parsed.is_some() {
            probes::tracks(s)
        } else {
            assert!(probes::tracks(s).is_none());
            probes::canonical(css)
        }
        .map(|v| v.into_iter().map(record).collect::<Vec<_>>());
        let mut runs: Vec<([u32; 5], usize)> = vec![];
        for r in result.iter().flatten() {
            if let Some(last) = runs.last_mut().filter(|l| l.0 == *r) {
                last.1 += 1
            } else {
                runs.push((*r, 1))
            }
        }
        println!(
            "{}",
            serde_json::json!(["tracks", css, result.map(|_| runs)])
        );
    }
}
