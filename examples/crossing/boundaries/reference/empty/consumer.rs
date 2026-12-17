    // Each register set occurs once on the original live vectors.
    // Preserve the same by-value word extraction as the emitter.
    let empty_count = cargo.iter().flatten().filter(|r| r.is_empty()).count() as u64;
    for (a, b) in groups.iter().flatten().zip(cargo.iter().flatten()) {
        assert_eq!(fast::value_cleared(&a.words()).unwrap(), u64::from(b.is_empty()));
    }
    #[inline(never)]
    fn outside(set: [u64; 4]) -> u64 {
        u64::from((set[0] | set[1] | set[2] | set[3]) == 0)
    }
    run(
        trial,
        app,
        "queries",
        64,
        empty_count,
        &mut [
            ("fast", &mut || black_box(&groups).iter().flatten()
                .map(|r| fast::value_cleared(&r.words()).unwrap()).sum()),
            ("outside", &mut || black_box(&groups).iter().flatten()
                .map(|r| outside(r.words())).sum()),
            ("layout", &mut || black_box(&groups).iter().flatten()
                .map(|r| u64::from(r.is_empty())).sum()),
            ("ship", &mut || black_box(&cargo).iter().flatten()
                .map(|r| u64::from(r.is_empty())).sum()),
        ],
    );
