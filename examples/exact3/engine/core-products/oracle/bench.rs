fn bench(n: usize, mut sample: impl FnMut(bool, usize)) {
    let arm = std::env::args().nth(1).unwrap();
    for pair in 0..8 {
        let mut times = [0; 2];
        for k in [pair % 2 == 0, pair % 2 != 0] {
            if arm != "paired" && (arm == "k") != k {
                continue;
            }
            let now = std::time::Instant::now();
            for i in 0..n {
                sample(k, std::hint::black_box(i));
            }
            times[k as usize] = now.elapsed().as_nanos();
        }
        if pair > 0 {
            println!("{} {}", times[0], times[1]);
        }
    }
}
fn bytes(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes().map(|x| format!("\\x{x:02x}")).collect::<String>()
    )
}
