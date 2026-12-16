//! BoxStyle admission, stock Rust against the K row (build-k.sh). Three
//! workloads over the public surface, named before measuring:
//! apply:   a default box, one to six declarations, sized_image and
//!          viewport_with_zero_minima (ns per box);
//! passes:  solver, paint and tree gaps over 64 boxes, one parent and 63
//!          children (ns per pass set);
//! inspect: BoxStyle::inspect of a box with six bindings (ns per box).
//! Seven rounds; the first is warm-up. A sink defeats dead-code removal.
use exact_core::{
    layout_seam::eligibility::*,
    style_ir::{Display, StylePropId as P, StyleValue as V},
};
use std::hint::black_box;
use std::time::Instant;

const DECLS: [(P, V); 6] = [
    (P::WIDTH, V::Percent(10_000)),
    (P::HEIGHT, V::Percent(10_000)),
    (P::DISPLAY, V::Display(Display::Flex)),
    (P::POSITION, V::Keyword(2)),
    (P::ALIGN_SELF, V::Keyword(3)),
    (P::BORDER_STYLE_TOP, V::Keyword(2)),
];

fn kind() -> BoxKind {
    BoxKind {
        plain_text: false,
        text: false,
        button: false,
        button_box: false,
        control: false,
        field: false,
        image: false,
        metadata: false,
    }
}

fn main() {
    println!("size_of BoxStyle {}", core::mem::size_of::<BoxStyle>());
    let mut boxes: Vec<BoxStyle> = (0..64).map(|_| BoxStyle::default()).collect();
    for (i, b) in boxes.iter_mut().enumerate() {
        for &(p, v) in &DECLS[..i % 6 + 1] {
            b.apply(p, v);
        }
    }
    let parent = |i: usize| (i != 0).then_some(0);
    for round in 0..7 {
        let mut sink = 0u32;
        let n = 100_000;
        let t = Instant::now();
        for i in 0..n {
            let mut b = BoxStyle::default();
            for &(p, v) in &DECLS[..black_box(i) % 6 + 1] {
                b.apply(p, v);
            }
            sink += b.sized_image() as u32 + b.viewport_with_zero_minima() as u32;
        }
        let apply = t.elapsed().as_nanos() as f64 / n as f64;
        let m = 10_000;
        let t = Instant::now();
        for _ in 0..m {
            solver_gaps(black_box(&boxes), parent, |_| Some(4), |_| sink += 1);
            paint_gaps(black_box(&boxes), parent, |_, _| sink += 1);
            tree_gaps(black_box(&boxes), parent, core::iter::empty(), false, |_| sink += 1);
        }
        let passes = t.elapsed().as_nanos() as f64 / m as f64;
        let t = Instant::now();
        for _ in 0..n {
            let bindings = DECLS.iter().map(|&(p, v)| BindingUse {
                name: "prop.style",
                style: Some((p, Some(v))),
                computed: None,
                computed_block_offset: false,
                text: false,
                written: true,
            });
            let b = BoxStyle::inspect(kind(), true, bindings, |_| sink += 1);
            sink += b.sized_image() as u32;
        }
        let inspect = t.elapsed().as_nanos() as f64 / n as f64;
        println!("round {round} apply {apply:.1} passes {passes:.1} inspect {inspect:.1} sink {}", black_box(sink));
    }
}
