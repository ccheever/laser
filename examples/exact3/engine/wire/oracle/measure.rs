use std::hint::black_box;
fn measure(mut work: impl FnMut(bool) -> u64) -> bool {
    let Some(mode) = std::env::args().nth(1) else {
        return false;
    };
    let mut run = |k| {
        let start = std::time::Instant::now();
        let check = black_box(work(k));
        (check, start.elapsed().as_nanos())
    };
    if mode == "pairs" {
        assert_eq!(run(false).0, run(true).0);
        for i in 0..5 {
            let mut pair = [(0, 0); 2];
            for j in 0..2 {
                let k = (i + j) % 2;
                pair[k] = run(k == 1);
            }
            assert_eq!(pair[0].0, pair[1].0);
            println!("{} {} {}", pair[0].1, pair[1].1, pair[0].0);
        }
    } else {
        println!("{}", run(mode == "k").0);
    }
    true
}
