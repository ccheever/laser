#[path = "candidate.rs"]
mod candidate;
#[path = "paint_ranges.rs"]
mod reference;

use std::{hint::black_box, time::Instant};
fn main() {
    let a = "component App\n  view\n    text \"Ink\" opacity=1\n";
    let b = a.replace("opacity=1", "opacity=0.8");
    let rust = || reference::Shift::literal(black_box(a), black_box(&b), false).unwrap();
    let laser = || candidate::Shift::literal(black_box(a), black_box(&b), false).unwrap();
    assert_eq!(
        serde_json::to_value(rust()).unwrap(),
        serde_json::to_value(laser()).unwrap()
    );
    for i in 0..9 {
        let measure = |k: bool| {
            let start = Instant::now();
            for _ in 0..10000 {
                if k {
                    black_box(laser());
                } else {
                    black_box(rust());
                }
            }
            start.elapsed().as_nanos()
        };
        let (r, k) = if i % 2 == 0 {
            (measure(false), measure(true))
        } else {
            let k = measure(true);
            (measure(false), k)
        };
        println!("{r} {k}");
    }
}
