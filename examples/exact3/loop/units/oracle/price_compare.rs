pub(super) fn lo_generated_sweeps() -> usize {
    use super::lo_port::ffi;
    let mut units = lo_empty();
    let mut seed = 0x5ca11ab1effu64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    let mut count = 0;
    for batch in 0..10_000 {
        let n = 1 + draw() as usize % 32;
        units.units.clear();
        let names = [
            "",
            "cargo",
            "cargo test",
            "cargo test -p loop",
            "true",
            "é",
            "a\0",
            "a",
            "aa",
            "no",
            "🍏",
        ];
        for i in 0..n {
            let cmd = names[draw() as usize % names.len()];
            let prep = if draw() % 3 == 0 {
                Some(names[draw() as usize % names.len()].into())
            } else {
                None
            };
            units.units.push(super::Unit {
                check: cmd.into(),
                prepare: prep,
                measured_ms: (i % 3 != 0).then(|| draw() % 3501),
                budget_ms: Some(draw() % 10000),
                ..Default::default()
            });
        }
        let (rows, text) = lo_rows(&units);
        let mut cells = vec![0x5a5a; 1 + 8 * n];
        let need = ffi::lo_units_price_start(&rows, text.as_bytes(), &mut cells).unwrap();
        assert_eq!(need, cells.len() as u64);
        let mut active = Active::new(&units);
        for position in 0..100 {
            let at = draw() as usize % n;
            let enter = !active.rows.contains_key(&at) || draw() % 3 == 0;
            active.apply(position, (at, enter));
            let (start, depth) = active.rows.get(&at).copied().unwrap_or_default();
            let status = ffi::lo_units_price_event(
                &rows,
                position as u32,
                at as u32,
                enter,
                false,
                &mut cells,
            )
            .unwrap();
            let k = 1 + 6 * at;
            let observed = [
                cells[0],
                if depth == 0 { 0 } else { cells[k] },
                cells[k + 1],
                cells[k + 2],
            ];
            let expected = [
                active.sum,
                start as u64,
                depth as u64,
                active.coverage[at] as u64,
            ];
            assert_eq!((status,observed),(0,expected),"batch {batch} position {position} index {at} entering {enter} rows {rows:?} names {text:?}");
            count += 1;
        }
    }
    count
}
