#![allow(dead_code)]
use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("SES_BINDINGS"));
}
mod stock {
    use contract_syntax::Span;
    use std::ops::Range;
    include!("edit_private.rs");
}
mod overlay {
    use super::k;
    use contract_syntax::Span;
    use std::ops::Range;
    include!("edit_projection.rs");
}

fn measure(text: &str, k_mode: bool) -> (u128, usize) {
    let now = Instant::now();
    let mut total = 0;
    for i in 0..50_000 {
        let start = black_box(i % 8 * 12 + 4);
        let text = black_box(text);
        let diff = if k_mode {
            overlay::changed_lines(text, start..start + 3, "gap=16\n  prop=3")
        } else {
            stock::changed_lines(text, start..start + 3, "gap=16\n  prop=3")
        };
        total += black_box(diff).iter().map(String::len).sum::<usize>();
    }
    (now.elapsed().as_nanos(), total)
}
fn main() {
    let text = "  a gap=8  \n".repeat(8);
    let mode = std::env::args().nth(1).unwrap();
    for _ in 0..11 {
        if mode == "paired" {
            let (r, x) = measure(&text, false);
            let (k, y) = measure(&text, true);
            let (c, z) = measure(&text, false);
            assert_eq!(x, y);
            assert_eq!(x, z);
            println!("{r},{k},{c},{}", 50_000 * text.len());
        } else {
            black_box(measure(&text, mode == "k"));
        }
    }
}
