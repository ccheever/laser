fn lo_rank_log(inputs: &LoCases, median_ms: f64, leaders: &LoCases) {
    use std::io::Write;
    let (rows, text) = lo_packed(inputs);
    let ids: Vec<_> = leaders
        .iter()
        .map(|pair| inputs.iter().position(|p| p == pair).unwrap())
        .collect();
    let path = std::env::var_os("LOOP_RANK_OBSERVATIONS").unwrap();
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(out, "{rows:?}\t{text:?}\t{}\t{ids:?}", median_ms.to_bits()).unwrap();
}

#[test]
fn lo_rank_cases() {
    let mut draw = 0x7d27be57187c00abu64;
    let run = |cases: LoCases| {
        let (ranked, median_ms) = lo_reference(cases.clone());
        lo_rank_log(&cases, median_ms, &ranked)
    };
    for n in 0..=19 {
        for k in 0..3 {
            let mut cases = Vec::new();
            for i in 0..n {
                draw = draw.wrapping_mul(6364136223846793005).wrapping_add(1);
                let name = ["", "a", "bé", "a\0", "é", "aab", "aa", "🍏", "##"][i % 9];
                let price = [0, draw % 5, draw >> 1][k];
                cases.push((name.into(), price));
            }
            run(cases);
        }
    }
    for sum in [
        1u64 << 63,
        (1 << 63) + 1025,
        (1 << 63) + 1024,
        (1 << 63) + 1023,
        (1 << 53) + 3,
        u64::MAX,
        u64::MAX - 1024,
        u64::MAX - 1023,
    ] {
        run(vec![("a".into(), 0), ("b".into(), sum)]);
    }
}
