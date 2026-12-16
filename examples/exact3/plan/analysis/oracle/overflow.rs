// Inputs whose wrapping products either equal one or hit a refusal
// before allocating a grid. The checked product must panic first.
use exact_plan_analysis::viewport::even_segments;
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for (x, y) in [
        (1, 1),
        (u32::MAX, 1),
        (65536, 65536),
        (u32::MAX, 2),
        (65537, 4294901761),
    ] {
        let v = std::panic::catch_unwind(|| even_segments(0., 0., x, y, 0.)).map_err(|_| ());
        println!("{x} {y} {v:?}");
    }
}
