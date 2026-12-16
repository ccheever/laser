// Run each entry normally, then return the same value before entering K.
// The same call trace requirement must reject the second run.
mod adapter;
mod private;
use std::any::Any;
use std::cell::RefCell;
use std::collections::BTreeSet;

#[derive(Default)]
struct Trace {
    calls: Vec<&'static str>,
    bypass: Option<Box<dyn Any>>,
    skipped: BTreeSet<usize>,
}
thread_local! { static TRACE: RefCell<Trace> = RefCell::default(); }

fn record(symbol: &'static str) {
    TRACE.with_borrow_mut(|log| log.calls.push(symbol));
}

fn early<T: 'static>(id: usize) -> Option<T> {
    TRACE.with_borrow_mut(|log| {
        let boxed = log.bypass.take()?;
        assert!(log.skipped.insert(id), "duplicate adapter entry {id}");
        Some(*boxed.downcast().unwrap())
    })
}

fn observed(expected: &[&str]) -> bool {
    TRACE.with_borrow_mut(|log| std::mem::take(&mut log.calls) == expected)
}

fn exercise<T: Clone + 'static>(expected: &[&str], f: impl Fn() -> T) -> T {
    let result = f();
    assert!(
        observed(expected),
        "missing or unexpected K calls for {expected:?}"
    );
    TRACE.with_borrow_mut(|log| log.bypass = Some(Box::new(result.clone())));
    let skipped = f();
    assert!(!observed(expected), "accepted bypass for {expected:?}");
    TRACE.with_borrow(|log| assert!(log.bypass.is_none() && log.calls.is_empty()));
    skipped
}

macro_rules! check {
    ($names:expr, $call:expr, $v:ident => $project:expr) => {{
        let want = {
            use exact_color::*;
            use private::{number, pq_nits};
            let $v = $call;
            $project
        };
        let got = {
            use adapter::*;
            let $v = exercise(&$names, || $call);
            $project
        };
        assert_eq!(got, want, "{}", stringify!($call));
    }};
}
macro_rules! wide {
    () => {
        Wide {
            space: Space::Srgb,
            c: [-0.0, 0.5, 0.25],
            alpha: 0.6,
            missing: [false; 4],
        }
    };
}
macro_rules! pixel {
    () => {
        Rgba8 {
            r: 12,
            g: 192,
            b: 40,
            a: 0.75,
        }
    };
}
macro_rules! rgba {
    ($p:ident) => {
        ($p.r, $p.g, $p.b, $p.a.to_bits())
    };
}
macro_rules! fields {
    ($v:ident) => {
        (
            $v.space as u32,
            $v.c.map(f64::to_bits),
            $v.alpha.to_bits(),
            $v.missing,
        )
    };
}
fn main() {
    check!(["color_parse"], parse("red"), v => match v.unwrap() {
        Parsed::Legacy(p,w) => (rgba!(p), fields!(w)),
        _ => panic!("unexpected parse"),
    });
    check!(["color_refusal","color_reason"], refusal("rgb (1 2 3)"), v => v);
    check!(["color_parse_profiled"], parse_profiled("color(--Ink 1 2 3 / 0.5)"), v =>
        v.map(|(name,c,a)| (name,c.into_iter().map(f64::to_bits).collect::<Vec<_>>(),a.to_bits())));
    check!(["color_name"], Space::XyzD50.name(), v => v);
    check!(["color_is_hdr"], Space::Rec2100Hlg.is_hdr(), v => v);
    check!(["color_new"], Wide::new(Space::Srgb, [-0.0,0.3,0.5],0.25), v => fields!(v));
    check!(["color_css"], wide!().css(), v => v);
    check!(["color_linear_srgb"], wide!().linear_srgb(), v => v.map(f64::to_bits));
    check!(["color_in_srgb"], wide!().in_srgb(), v => v);
    check!(["color_srgb8"], wide!().srgb8(), p => rgba!(p));
    check!(["color_display_p3_8"], wide!().display_p3_8(), p => rgba!(p));
    check!(["color_srgb8_to_p3"], srgb8_to_p3(pixel!()), p => rgba!(p));
    check!(["color_p3_8_to_srgb"], p3_8_to_srgb(pixel!()), p => rgba!(p));
    check!(["color_srgb_to_linear"], srgb_to_linear(0.3), v => v.to_bits());
    check!(["color_linear_to_srgb"], linear_to_srgb(0.3), v => v.to_bits());
    check!(["color_linear_to_oklab"], linear_to_oklab([0.1,0.2,0.3]), v => v.map(f64::to_bits));
    check!(["color_rec2100_from_linear_srgb"], rec2100_from_linear_srgb(Space::Rec2100Pq, [0.2,0.3,0.4]), v => v.unwrap().map(f64::to_bits));
    check!(["color_mix_tag"], MixSpace::XyzD50.own(), v => v as u32);
    check!(["color_mix_tag","color_from_linear_srgb"], MixSpace::Lab.from_linear_srgb([0.1,0.2,0.3]), v => v.map(f64::to_bits));
    check!(["color_mix_tag","color_to_linear_srgb"], MixSpace::Hsl.to_linear_srgb([60.0,0.25,0.5]), v => v.map(f64::to_bits));
    check!(["color_interpolation","color_mix_index"], Interpolation::parse(&["in","hsl","longer","hue"]), v =>
        v.map(|(h,n)| (h.space as u32,h.hue as u32,n)));
    check!(["color_mix_tag","color_interpolation_css"], Interpolation::OKLAB.css(), v => v);
    check!(["color_hue"], hue_arc(350.0,10.0,HueMethod::Shorter,true), v => v.to_bits());
    check!(["color_mix_tag","color_mix"], mix(&wide!(), &wide!(), 0.25, Interpolation::OKLAB), v =>
        (v.0.map(f64::to_bits),v.1.to_bits()));
    check!(["color_number_probe"], number("-.125e2"), v => v.map(f64::to_bits));
    check!(["color_pq_probe"], pq_nits(0.5), v => v.to_bits());
    let n = TRACE.with_borrow(|log| log.skipped.len());
    assert_eq!(n, adapter::ENTRIES);
    println!("Matched {n} adapter entries and rejected {n} early returns");
}
