impl Units {
    fn lo_copy_port(&self, mut visit: impl FnMut(&str, u64)) {
        #[cfg(test)]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("copies") {
            return;
        }
        let (prices, keys, rows, text) = lo_copy_data(self);
        let mut state = vec![0; 1 + 8 * self.units.len()];
        let mut cells = vec![0; 2 + 4 * self.units.len() + 2 * (rows.len() / 5)];
        let status = super::lo_port::ffi::lo_units_copies(
            &prices,
            &keys,
            &rows,
            text.as_bytes(),
            cfg!(debug_assertions),
            &mut cells,
            &mut state,
        )
        .unwrap();
        assert_eq!(status, 0, "copied declarations failed");
        count_selection!(self.work.steps(cells[0]));
        let base = 2 + 2 * self.units.len() + 2 * (rows.len() / 5);
        for row in cells[base..base + cells[1] as usize * 2].chunks_exact(2) {
            visit(&self.units[row[0] as usize].id, row[1]);
        }
    }
}

#[cfg(test)]
pub(super) fn lo_copy_contract() {
    let mut units = lo_empty();
    units.units.push(super::Unit {
        id: "copied/a.toml:a.b".into(),
        source: Some("copied/a.toml".into()),
        check: "test".into(),
        measured_ms: Some(14),
        gate: Some(true),
        ..Default::default()
    });
    let mut row = toml::Table::new();
    row.insert("check".into(), toml::Value::String("test".into()));
    units.copy_rows.insert(
        "copied/a.toml".into(),
        vec![("a".into(), toml::Value::Table(row))],
    );
    let mut results = Vec::new();
    units.lo_copy_port(|_, sum| results.push(sum));
    assert_eq!(results, [14]);
}
