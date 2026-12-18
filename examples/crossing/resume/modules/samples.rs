//! @ref LLP 0049.017.009.000#evidence-and-decision
use std::hint::black_box;
use std::time::Instant;

// One warmup, then interleaved forward and reverse passes. Each row
// is an observation in ns per application of the whole fixture.
pub fn paired<const N: usize>(
    group: &str,
    reps: usize,
    names: [&str; N],
    mut apply: impl FnMut(usize),
) {
    for round in 0..=16 {
        for i in 0..N {
            let j = if round % 2 == 0 { i } else { N - 1 - i };
            let start = Instant::now();
            for _ in 0..reps {
                apply(black_box(j));
            }
            let ns = start.elapsed().as_nanos() as f64 / reps as f64;
            if round != 0 {
                println!("{group},{round},{},{ns:.4}", names[j]);
            }
        }
    }
}
