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

// Fault mode still runs the real adapter before replacing its answer.
// The negative control must lose sensitivity to the challenged K result.
fn r9_answer<T>(actual: T, original: impl FnOnce() -> T) -> T {
    static RESTORE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *RESTORE.get_or_init(|| std::env::var_os("R9_RUST").is_some()) {
        std::hint::black_box(actual);
        original()
    } else { actual }
}
fn generated(full:u32) -> u32 {
    if std::env::var_os("R9").is_some() || std::env::var_os("ITERATE").is_some() { 1024 } else { full }
}
