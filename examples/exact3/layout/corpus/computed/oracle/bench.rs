mod lc {
    include!(concat!(env!("LC_LIB"), "/computed.rs"));
}
fn main() {
    use std::{hint::black_box, time::Instant};
    let k = std::env::args().nth(1).unwrap() == "k";
    let inputs = [
        ("2.015625px", "2.01562px"),
        ("10px 19px 19px", "10px 19px 19px"),
        ("12px repeat(auto-fit, 25px)", "12px repeat(auto-fit, 25px)"),
        ("2.03125px", "2.01562px"),
        ("auto", "none"),
        ("10px 19px", "10px 19px 19px"),
        ("25%", "25px"),
    ];
    let run = || {
        let start = Instant::now();
        let mut yes = 0;
        for _ in 0..5000 {
            for &(a, b) in black_box(&inputs) {
                let v = if k {
                    lc::lc_computed_agree(a.as_bytes(), b.as_bytes()).unwrap()
                } else {
                    computed::agree(a, b)
                };
                yes += black_box(v) as usize;
            }
        }
        let elapsed = start.elapsed().as_nanos();
        assert_eq!(yes, 15000);
        elapsed
    };
    run();
    println!("{}", run());
}
