fn lo_rank(cases: &LoCases) -> (LoCases, f64) {
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("rank") {
        return (Vec::new(), 0.0);
    }
    let (rows, text) = lo_packed(cases);
    let mut out = vec![0u64; cases.len() + 2];
    let code =
        super::lo_port::ffi::lo_units_rank(&rows, &text, cfg!(debug_assertions), &mut out).unwrap();
    assert_eq!(code, 0);
    let largest = out[2..2 + out[0] as usize]
        .iter()
        .map(|&i| cases[i as usize].clone())
        .collect();
    (largest, f64::from_bits(out[1]))
}

#[cfg(test)]
pub(super) fn lo_rank_contract() {
    let cases = vec![
        ("z".into(), 1),
        ("b".into(), 2),
        ("a".into(), 2),
        ("c".into(), 1),
    ];
    let (largest, median) = lo_rank(&cases);
    assert_eq!(median, 1.5);
    assert_eq!(largest, [2usize, 1, 3, 0].map(|i| cases[i].clone()));
}
