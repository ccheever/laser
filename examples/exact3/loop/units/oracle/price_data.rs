fn lo_rows(units: &Units) -> (Vec<u64>, String) {
    let mut text = String::new();
    let mut put = |s: &str| {
        let span = (text.len() as u64) << 32 | s.len() as u64;
        text.push_str(s);
        span
    };
    let mut rows = Vec::new();
    for u in &units.units {
        let prep = u.prepare.as_deref().map(&mut put).unwrap_or(u64::MAX);
        rows.extend([
            prep,
            put(&u.check),
            u.measured_ms.is_some() as u64,
            u.measured_ms.unwrap_or_default(),
            u.budget_ms.unwrap_or_default(),
        ]);
    }
    (rows, text)
}

fn lo_empty() -> Units {
    Units {
        #[cfg(test)]
        work: Default::default(),
        units: Vec::new(),
        selection_margin_ms: 0,
        pools: Default::default(),
        packages: Default::default(),
        targets: crate::hourly::artifacts::Targets::new(std::iter::empty()),
        scope: None,
        owner_by_directory: Default::default(),
        metadata_seconds: 0.0,
        environment: None,
        build: Default::default(),
        target: Default::default(),
        copy_rows: Default::default(),
        inputs: Default::default(),
    }
}
