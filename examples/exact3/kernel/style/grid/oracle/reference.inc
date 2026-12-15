use exact_kernel_style::style::grid::{ks_ident, ks_words, GridLine, GridPlacement, GridTracks};
fn line(v: &GridLine) -> (u32, u32, &str) {
    fn signed(v: i16) -> u32 {
        (u32::from(v < 0) << 31) | u32::from(v.unsigned_abs())
    }
    match v {
        GridLine::Auto => (0, 0, ""),
        GridLine::Line(n) => (1, signed(*n), ""),
        GridLine::NamedLine(s, n) => (2, signed(*n), s),
        GridLine::Span(n) => (3, *n as u32, ""),
        GridLine::NamedSpan(s, n) => (4, *n as u32, s),
    }
}
use exact_kernel_style::style::grid::{
    ks_math, GridFitContent as Fit, GridRepeatCount as Repeat, GridTrack as T,
    GridTrackComponent as Comp, GridTrackMax as Hi, GridTrackMin as Lo,
};
include!("grid_lex.inc");
fn marker(t: u32, value: u32) -> u64 {
    t as u64 | ((value as u64) << 32)
}
fn names(ns: &[String], result: &mut Vec<(u64, String)>) {
    for name in ns {
        result.push((13, name.clone()))
    }
}
fn track(t: &T, v: &mut Vec<(u64, String)>) {
    let event = match t {
        T::Points(x) => marker(1, x.to_bits()),
        T::Percent(x) => marker(2, x.to_bits()),
        T::Fr(x) => marker(3, x.to_bits()),
        T::Auto => 4,
        T::MinContent => 5,
        T::MaxContent => 6,
        T::Calc(c) => {
            let mut css = String::new();
            c.css(&mut css);
            v.push((7, css));
            return;
        }
        T::FitContent(Fit::Points(x)) => marker(8, x.to_bits()),
        T::FitContent(Fit::Percent(x)) => marker(9, x.to_bits()),
        T::MinMax(a, b) => {
            v.push((10, String::new()));
            let left = match a {
                Lo::Points(x) => T::Points(*x),
                Lo::Percent(x) => T::Percent(*x),
                Lo::Auto => T::Auto,
                Lo::MinContent => T::MinContent,
                Lo::MaxContent => T::MaxContent,
                Lo::Calc(c) => T::Calc(c.clone()),
            };
            let right = match b {
                Hi::Points(x) => T::Points(*x),
                Hi::Percent(x) => T::Percent(*x),
                Hi::Fr(x) => T::Fr(*x),
                Hi::Auto => T::Auto,
                Hi::MinContent => T::MinContent,
                Hi::MaxContent => T::MaxContent,
                Hi::Calc(c) => T::Calc(c.clone()),
            };
            track(&left, v);
            track(&right, v);
            return;
        }
    };
    v.push((event, String::new()))
}
fn expected(t: &GridTracks) -> Vec<(u64, String)> {
    let mut v = vec![];
    let lines = t.line_names();
    for (i, item) in t.components().iter().enumerate() {
        names(&lines[i], &mut v);
        match item {
            Comp::Single(n) => track(n, &mut v),
            Comp::Repeat(r) => {
                let count = match r.count {
                    Repeat::AutoFill => 65536,
                    Repeat::AutoFit => 65537,
                    Repeat::Count(n) => n as u32,
                };
                v.push((marker(11, count), String::new()));
                for (j, n) in r.tracks.iter().enumerate() {
                    names(&r.line_names[j], &mut v);
                    track(n, &mut v)
                }
                names(r.line_names.last().unwrap(), &mut v);
                v.push((12, String::new()))
            }
        }
    }
    if let Some(last) = lines.last() {
        names(last, &mut v)
    }
    v
}
