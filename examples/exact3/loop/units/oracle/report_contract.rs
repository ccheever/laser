#[cfg(test)]
pub(super) fn lo_report_contract() {
    let mut units = lo_empty();
    units.selection_margin_ms = 5;
    for (id, check, ms, paths) in [("a", "x", 4, vec!["p"]), ("b", "y", 3, vec!["p", "q"]), ("c", "x", 4, vec!["."])] {
        units.units.push(super::Unit {
            id: id.into(),
            check: check.into(),
            gate: Some(true),
            measured_ms: Some(ms),
            paths: paths.into_iter().map(str::to_string).collect(),
            ..Default::default()
        });
    }
    let mut rows = Vec::new();
    let (d, errors) = units.budget_report_for(Some(&mut rows));
    assert_eq!(d.largest, [("p".to_string(), 7), ("q".to_string(), 7)]);
    assert_eq!((d.count, d.median_ms, d.wide_ms), (2, 7.0, 7));
    assert_eq!(rows, [("p".to_string(), 7, vec![0, 1, 2]), ("q".to_string(), 7, vec![1, 2])]);
    assert_eq!(errors.len(), 2);
    assert!(errors[0].starts_with("p: blocking measurements sum to 7 ms"));
    assert!(errors[1].contains("units: [\"y\", \"x\"]"));
}
