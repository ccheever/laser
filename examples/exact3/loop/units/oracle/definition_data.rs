struct LoDefinition {
    info: [u64; 5],
    readings: Vec<u64>,
    words: Vec<u64>,
    counts: [usize; 2],
    text: String,
}

fn lo_definition_data(
    unit: &Unit,
    has_requires: bool,
    measuring: bool,
    hourly_build: bool,
    valid_tool: bool,
    warm_match: bool,
) -> LoDefinition {
    let mut flags = unit.gate.map_or(0, |v| 1 + v as u64);
    for (i, present) in [
        measuring,
        has_requires,
        unit.warm,
        unit.daily,
        unit.block_on_dependency_change,
        unit.unavailable_exit.is_some(),
        unit.hourly_seconds.is_some(),
        unit.budget_ms.is_some(),
        unit.measured_ms.is_some(),
        unit.max_format_files.is_some(),
        hourly_build,
        valid_tool,
        warm_match,
        unit.prepare.is_some(),
        unit.builds.is_some(),
        unit.package.is_some(),
    ]
    .into_iter()
    .enumerate()
    {
        flags |= (present as u64) << (i + 2);
    }
    let info = [
        flags,
        unit.budget_ms.unwrap_or_default(),
        unit.measured_ms.unwrap_or_default(),
        unit.hourly_seconds.unwrap_or_default().to_bits(),
        unit.unavailable_exit.unwrap_or_default() as u32 as u64,
    ];
    let mut text = String::new();
    let mut put = |value: &String| {
        let key = (text.len() as u64) << 32 | value.len() as u64;
        text.push_str(value);
        key
    };
    let mut words = vec![put(&unit.check)];
    let awaited = unit.awaited.as_ref();
    for word in [
        unit.tool_build.as_ref(),
        unit.build_prepare.as_ref(),
        awaited.map(|v| &v.reason),
        awaited.map(|v| &v.until),
        awaited.and_then(|v| v.diagnostic.as_ref()),
    ] {
        words.push(word.map_or(u64::MAX, &mut put));
    }
    let counts = [unit.paths.len(), unit.exclusive.len()];
    words.extend(
        unit.paths
            .iter()
            .chain(&unit.exclusive)
            .chain(&unit.requires)
            .map(put),
    );
    LoDefinition {
        info,
        readings: unit.readings_ms.map(Vec::from).unwrap_or_default(),
        words,
        counts,
        text,
    }
}
