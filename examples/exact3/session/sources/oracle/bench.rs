use contract_syntax::Span;
use exact_session::authored::Shift;
use std::{hint::black_box, time::Instant};

#[allow(dead_code)]
mod k {
    include!(env!("SES_BINDINGS"));
}

fn measure(text: &str, k_mode: bool) -> (u128, u64) {
    let now = Instant::now();
    let mut total = 0;
    for i in 0..100_000 {
        let line = black_box(i % 32 + 1);
        let text = black_box(text);
        let [a, b] = if k_mode {
            let mut offsets = [0; 2];
            assert!(k::ses_shift_range(text.as_bytes(), line, 2, 8, &mut offsets).unwrap());
            offsets
        } else {
            let mut s = Span::default();
            s.line = line;
            s.col = 2;
            s.end_col = 8;
            Shift::range(text, s)
        };
        total += u64::from(black_box(a + b));
    }
    (now.elapsed().as_nanos(), total)
}
fn main() {
    let text = "line 1 αβ\ntext here\r\n🌿🌿\n\n".repeat(8);
    let mode = std::env::args().nth(1).unwrap();
    for _ in 0..11 {
        if mode == "paired" {
            let (r, x) = measure(&text, false);
            let (k, y) = measure(&text, true);
            let (c, z) = measure(&text, false);
            assert_eq!(x, y);
            assert_eq!(x, z);
            println!("{r},{k},{c},{}", 100_000 * text.len());
        } else {
            black_box(measure(&text, mode == "k"));
        }
    }
}
