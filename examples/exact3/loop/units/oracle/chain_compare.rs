pub(super) fn lo_chain_compare() -> usize {
    let mut seed = 0x9baef112u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    let samples = lo_chain_inputs();
    for _ in 0..1_000_000 {
        let (a, bun, fail) = &samples[draw() as usize % samples.len()];
        let b = &samples[draw() as usize % samples.len()].0;
        let sep = ["", " ", " && ", " ; ", " || ", " | ", "\r", "\n"][draw() as usize % 8];
        let cmd = format!("{a}{sep}{b}");
        let mut want = Vec::new();
        let mut seen = Vec::new();
        let parsed = std::cell::OnceCell::new();
        let expected = lo_stock_chain(
            &cmd,
            *bun,
            || parsed.get_or_init(|| lo_parse(&cmd)).as_deref(),
            |step, file| {
                want.push((step.words.clone(), file.cloned()));
                want.len() != *fail
            },
        );
        let result = lo_chain(&cmd, *bun, |step, file| {
            seen.push((step.words.clone(), file.cloned()));
            seen.len() != *fail
        });
        assert_eq!((expected, want), (result, seen));
    }
    1_000_000
}
