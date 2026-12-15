use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("PLAN_BINDINGS"));
}
fn main() {
    let tags = [
        "ca-gregory-hc-h23",
        "HC-h12",
        "HC-H24",
        "",
        "key-ca-nu-hc-h23-more",
    ];
    let run = |which: bool| {
        let now = Instant::now();
        let mut sum = 0;
        for _ in 0..50000 {
            for tag in tags {
                let t = black_box(tag);
                sum += black_box(if which {
                    k::plan_hour_cycle(t.as_bytes()).unwrap()
                } else {
                    match exact_plan::strings::hour_cycle(t) {
                        Some("h12") => 12,
                        Some("h23") => 23,
                        None => 0,
                        _ => unreachable!(),
                    }
                });
            }
        }
        assert_eq!(sum, 58 * 50000);
        now.elapsed().as_nanos()
    };
    run(false);
    run(true);
    println!("pair,rust_ns,k_ns,control_rust_ns");
    for i in 0..15 {
        let a = run(i % 2 == 1);
        let b = run(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("{i},{r},{k},{}", run(false));
    }
}
