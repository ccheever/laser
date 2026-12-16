#[path = "admission.rs"]
mod judge;
mod k {
    include!(env!("GM_ABI"));
}
use std::{hint::black_box, time::Instant};
fn main() {
    let which = std::env::args().nth(1).unwrap();
    let mut total = 0;
    let start = Instant::now();
    for j in 0..200_000 {
        let x = black_box((j % 171 + 1) as f64);
        let miss = if which == "rust" {
            !judge::judge_by([judge::BARS[0]], [Some([x, 100.])]).is_empty()
        } else {
            k::gm_judge(
                &k::GmPair {
                    present: 1,
                    native: x,
                    control: 100.,
                },
                0.85,
            )
            .unwrap()
            .status
                == 1
        };
        total += black_box(miss) as u64;
    }
    println!("{} {}", start.elapsed().as_nanos(), total);
}
