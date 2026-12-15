pub(super) fn lo_route_compare() -> usize {
    let mut seed = 0x9baef112u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    let rows = lo_route_inputs();
    for _ in 0..1_000_000 {
        let a = &rows[draw() as usize % rows.len()];
        let b = &rows[draw() as usize % rows.len()];
        let mut paths = a.paths.clone();
        paths.extend_from_slice(&b.paths);
        let sample = LoRow {
            gate: draw() % 8 != 0,
            source: draw() % 8 != 0,
            exempt: a.exempt,
            prepare: b.prepare,
            paths,
            package: b.package.clone(),
            failure: (draw() % 6) as u32,
        };
        let mut expected = Vec::new();
        let mut seen = Vec::new();
        let want = lo_route_stock(&sample, |code| {
            expected.push(code);
            code != sample.failure
        });
        let got = lo_route(
            sample.gate,
            sample.source,
            sample.exempt,
            sample.prepare,
            &sample.paths,
            sample.package.as_ref(),
            |code| {
                seen.push(code);
                code != sample.failure
            },
        );
        assert_eq!((want, expected), (got, seen));
    }
    1_000_000
}
