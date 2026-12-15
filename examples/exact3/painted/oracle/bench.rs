mod k {
    include!(env!("LANE_ABI"));
}
use exact_painted::{Clip, Drawing, Read};
use std::{hint::black_box, time::Instant};
fn main() {
    let r = Read {
        revision: 1,
        accessibility: vec![],
        covered: vec![],
        owned: vec![],
        display: vec![
            Drawing {
                node: 1,
                rectangle: (0., 0., 1., 1.),
                paint: None,
                font: None,
                colour: None,
                heading: None,
                text: None,
                drawn_by_role: None,
                clip: Clip::Unclipped
            };
            128
        ],
    };
    let tags = [1u8; 128];
    let run = |native: bool| {
        let now = Instant::now();
        for _ in 0..50000 {
            let pass = if native {
                k::painted_clips(black_box(&tags)).unwrap()
            } else {
                black_box(&r).require_clips().is_ok()
            };
            assert!(black_box(pass));
        }
        now.elapsed().as_nanos()
    };
    match std::env::args().nth(1).unwrap().as_str() {
        "rust" => println!("{}", run(false)),
        "k" => println!("{}", run(true)),
        _ => {
            for i in 0..9 {
                let a = run(i % 2 == 1);
                let b = run(i % 2 == 0);
                let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
                println!("{r} {k}");
            }
        }
    }
}
