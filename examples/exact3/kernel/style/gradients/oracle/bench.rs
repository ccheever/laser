use exact_kernel_style::gradient::BackgroundImage;
use std::hint::black_box;

fn main() {
    // Every pass admits two single layers, one two-layer image, and none.
    // The rejection is part of the ordered result too.
    let inputs = [
        "linear-gradient(to bottom right,red 10%, green,blue 80%)",
        "repeating-linear-gradient(45deg, transparent 0 3px, black 3px 6px)",
        "conic-gradient(from 180deg at 20% 5px, white, black), radial-gradient(circle closest-side, #abc, #123)",
        "none",
        "linear-gradient(#fff 101%,black)",
    ];
    let run = |s: &str| match BackgroundImage::check(black_box(s)) {
        Ok(image) => image.css(),
        Err(reason) => reason.to_owned(),
    };
    for s in inputs {
        println!("{}", run(s));
    }
    let mut total = 0usize;
    for _ in 0..100 {
        for s in inputs {
            black_box(run(s));
        }
    }
    let start = std::time::Instant::now();
    for _ in 0..3000 {
        for s in inputs {
            total += black_box(run(s)).len();
        }
    }
    println!("{} {total}", start.elapsed().as_nanos());
}
