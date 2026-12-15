pub fn lo_selection_compare() -> usize {
    let mut seed = 0x67831f39;
    for index in 0..1_000_000 {
        let case = lo_selection_sample(&mut seed, index);
        let (expected, events, mut text) = lo_selection_reference(&case);
        let (rows, keys, hits, _) = lo_selection_inputs(&case.units, &case.paths, Some(&case.hits));
        let mut events = events.into_iter();
        let actual = lo_select_run(
            case.all,
            &rows,
            &keys,
            &hits,
            &mut text,
            |op, i, r, _, dst| {
                let (kind, path, row, answer, closure) = events.next().unwrap();
                assert_eq!(op, kind);
                if op != 4 {
                    assert_eq!(i, path)
                }
                if op > 2 {
                    assert_eq!(r, row)
                }
                *dst = closure;
                answer
            },
        );
        assert!(events.next().is_none());
        assert_eq!(actual.gate, expected.gate);
        assert_eq!(actual.hourly, expected.hourly);
        assert_eq!(actual.widened, expected.widened);
    }
    1_000_000
}
