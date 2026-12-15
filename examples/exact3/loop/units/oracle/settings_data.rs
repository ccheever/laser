struct LoSettings {
    ids: Vec<u64>,
    checks: Vec<u64>,
    rows: Vec<u64>,
    tools: Vec<u64>,
    builds: Vec<u64>,
    resources: Vec<u64>,
    names: Vec<u64>,
    text: String,
}

fn lo_settings_word(text: &mut String, word: &str) -> u64 {
    let span = (text.len() as u64) << 32 | word.len() as u64;
    text.push_str(word);
    span
}

fn lo_settings_list<'a>(
    names: &mut Vec<u64>,
    text: &mut String,
    values: impl Iterator<Item = &'a String>,
) -> u64 {
    let start = names.len();
    names.extend(values.map(|name| lo_settings_word(text, name)));
    (start as u64) << 32 | (names.len() - start) as u64
}

fn lo_settings_data(units: &[Unit], settings: &Settings) -> LoSettings {
    let mut text = String::new();
    let mut names = Vec::new();
    let mut rows = Vec::new();
    let mut checks = Vec::new();
    let mut ids = Vec::new();
    for u in units {
        ids.push(lo_settings_word(&mut text, &u.id));
        checks.push(lo_settings_word(&mut text, &u.check));
        let mut flags =
            u.gate.map_or(0, |x| 1 + x as u64) | u.platform.map_or(2, |x| x as u64) << 2;
        for (i, present) in [
            u.quiet,
            u.builds.is_some(),
            u.simulator_slots.is_some(),
            u.linux_budget_ms.is_some(),
            u.budget_ms.is_some(),
            u.measured_ms.is_some(),
        ]
        .into_iter()
        .enumerate()
        {
            flags |= (present as u64) << (i + 4);
        }
        let exclusive = lo_settings_list(&mut names, &mut text, u.exclusive.iter());
        let products =
            lo_settings_list(&mut names, &mut text, u.prebuilt.iter().chain(&u.publishes));
        rows.extend([
            flags,
            u.linux_budget_ms.unwrap_or_default(),
            exclusive,
            products,
        ]);
    }
    let tools = settings
        .hourly_tools
        .keys()
        .map(|command| lo_settings_word(&mut text, command))
        .collect();
    let mut builds = Vec::new();
    for (command, reason) in &settings.hourly_builds {
        builds.extend([
            lo_settings_word(&mut text, command),
            lo_settings_word(&mut text, reason),
        ]);
    }
    let mut resources = Vec::new();
    for (command, values) in &settings.hourly_resources {
        resources.extend([
            lo_settings_word(&mut text, command),
            lo_settings_list(&mut names, &mut text, values.iter()),
        ]);
    }
    LoSettings {
        ids,
        checks,
        rows,
        tools,
        builds,
        resources,
        names,
        text,
    }
}
