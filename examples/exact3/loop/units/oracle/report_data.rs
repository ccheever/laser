// The catalog projection of shared/unit_catalog.lsrk: five counts, 28 words
// per unit, 4 per package, 5 per copied row, then labels and numbers. Spans
// index the text; all ones is absent. Inputs flag each package's declared inputs.
fn lo_report_catalog(units: &Units) -> (Vec<u64>, Vec<u8>, Vec<u8>) {
    const ABSENT: u64 = u64::MAX;
    let mut text = Vec::new();
    let mut labels = Vec::new();
    let mut numbers = Vec::new();
    fn put(text: &mut Vec<u8>, s: &str) -> u64 {
        let word = (text.len() as u64) << 32 | s.len() as u64;
        text.extend_from_slice(s.as_bytes());
        word
    }
    let opt = |text: &mut Vec<u8>, s: Option<&str>| s.map_or(ABSENT, |s| put(text, s));
    let list = |text: &mut Vec<u8>, labels: &mut Vec<u64>, items: &[String]| {
        let start = labels.len() as u64;
        for s in items {
            labels.push(put(text, s));
        }
        start << 32 | items.len() as u64
    };
    let mut rows = Vec::new();
    for u in &units.units {
        let awaited = u.awaited.as_ref();
        let readings = u.readings_ms.map_or(ABSENT, |r| {
            let start = numbers.len() as u64;
            numbers.extend(r);
            start << 32 | 5
        });
        let present = [
            u.hourly_seconds.is_some(),
            u.budget_ms.is_some(),
            u.linux_budget_ms.is_some(),
            u.measured_ms.is_some(),
            u.max_format_files.is_some(),
            u.simulator_slots.is_some(),
            u.unavailable_exit.is_some(),
        ]
        .iter()
        .enumerate()
        .fold(0, |bits, (i, &on)| bits | (on as u64) << i);
        let flags = [u.whole_tables, u.cargo_inputs, u.quiet, u.daily, u.warm, u.block_on_dependency_change]
            .iter()
            .enumerate()
            .fold(0, |bits, (i, &on)| bits | (on as u64) << i);
        let row = [
            put(&mut text, &u.id),
            opt(&mut text, u.source.as_deref()),
            put(&mut text, &u.check),
            opt(&mut text, u.prepare.as_deref()),
            opt(&mut text, u.build_prepare.as_deref()),
            opt(&mut text, u.tool_build.as_deref()),
            opt(&mut text, u.publishes.as_deref()),
            opt(&mut text, u.builds.as_deref()),
            opt(&mut text, u.package.as_deref()),
            opt(&mut text, awaited.map(|a| a.reason.as_str())),
            opt(&mut text, awaited.map(|a| a.until.as_str())),
            opt(&mut text, awaited.and_then(|a| a.diagnostic.as_deref())),
            list(&mut text, &mut labels, &u.exclusive),
            list(&mut text, &mut labels, &u.prebuilt),
            list(&mut text, &mut labels, &u.paths),
            list(&mut text, &mut labels, &u.requires),
            readings,
            u.hourly_seconds.map_or(0, f64::to_bits),
            u.budget_ms.unwrap_or(0),
            u.linux_budget_ms.unwrap_or(0),
            u.measured_ms.unwrap_or(0),
            u.max_format_files.map_or(0, |v| v as u64),
            u.simulator_slots.map_or(0, |v| v as u64),
            u.unavailable_exit.map_or(0, |v| v as i64 as u64),
            present,
            flags,
            match u.gate {
                None => 0,
                Some(false) => 1,
                Some(true) => 2,
            },
            match u.platform {
                None => 0xffffffff,
                Some(super::Platform::Linux) => 0,
                Some(super::Platform::Macos) => 1,
            },
        ];
        rows.extend(row);
    }
    let mut packages = Vec::new();
    let mut inputs = Vec::new();
    for (name, p) in &units.packages {
        let names: Vec<String> = p.dependencies.iter().cloned().collect();
        packages.extend([
            put(&mut text, name),
            put(&mut text, &p.directory),
            list(&mut text, &mut labels, &names),
            p.member as u64,
        ]);
        inputs.push(units.inputs.contains_key(name) as u8);
    }
    let mut copies = Vec::new();
    for (file, entries) in &units.copy_rows {
        for (at, row) in entries {
            let [check, package, prepare] = super::copy_signature(row);
            copies.extend([
                put(&mut text, file),
                put(&mut text, at),
                opt(&mut text, check),
                opt(&mut text, package),
                opt(&mut text, prepare),
            ]);
        }
    }
    let counts = [
        units.units.len(),
        units.packages.len(),
        copies.len() / 5,
        labels.len(),
        numbers.len(),
    ];
    let mut words: Vec<u64> = counts.iter().map(|&n| n as u64).collect();
    words.extend(rows);
    words.extend(packages);
    words.extend(copies);
    words.extend(labels);
    words.extend(numbers);
    (words, text, inputs)
}
