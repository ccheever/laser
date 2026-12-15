use exact_layout::ShapeParagraph;
use std::{hint::black_box, time::Instant};

fn measure(text: &str, k: bool) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    for _ in 0..10000 {
        let t = black_box(text);
        let hash = if k {
            let mut store = vec![0; t.len()];
            let hash = text_k::la_text_construct(t.as_bytes(), &mut store).unwrap();
            black_box(&store);
            hash
        } else {
            let p = ShapeParagraph::from(t);
            black_box(p.as_str());
            p.hash()
        };
        sum = sum.wrapping_add(hash);
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    let text = "aé€🦀Z".repeat(32);
    println!(
        "paragraph UTF-8 bytes={} iterations=10000 rust_ns k_ns rust_control_ns checksum",
        text.len()
    );
    for i in 0..8 {
        let (r, k) = if i % 2 == 0 {
            (measure(&text, false), measure(&text, true))
        } else {
            let k = measure(&text, true);
            (measure(&text, false), k)
        };
        let c = measure(&text, false);
        assert_eq!(r.1, k.1);
        assert_eq!(r.1, c.1);
        if i != 0 {
            println!("{} {} {} {}", r.0, k.0, c.0, r.1);
        }
    }
}
