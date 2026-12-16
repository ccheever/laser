// Run the pinned exclusion loop with the resource provider's outputs.
// Only the provider and the Cell carrying its effect are supplied here.
fn compare_exclusions(
    item: &str,
    resources: Vec<String>,
    deps: Vec<String>,
    visits: Vec<(&str, Vec<String>)>,
    record: Option<&mut Vec<serde_json::Value>>,
) {
    let mut loan = VisitLoans::default();
    loan.group(resources.clone());
    loan.group(deps.clone());
    for (name, active) in &visits {
        loan.group(std::iter::once(name.to_string()).chain(active.iter().cloned()));
    }
    let (expected, effect) = exclusion_reference(
        item,
        resources,
        VersionInputs {
            values: deps.clone(),
            router: None,
        },
        visits,
    );
    if let Some(out) = record {
        let mut marks = vec![u32::from(effect)];
        let mut text = String::new();
        for dep in &expected.values {
            text.push_str(dep);
            marks.push(text.len() as u32);
        }
        out.push(serde_json::json!([
            21,
            item,
            loan.text,
            loan.ends,
            text.as_bytes(),
            loan.groups,
            marks
        ]));
    }
    let mut actual = deps;
    assert_eq!(loan.apply(item, &mut actual), effect);
    assert_eq!(actual, expected.values);
}

fn exclusion_case(x: u64, name: &str, record: Option<&mut Vec<serde_json::Value>>) {
    let set = |mask: u64| {
        ["", "d", "da", "s0", "é", "🛶"]
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, s)| s.to_string())
            .collect::<Vec<_>>()
    };
    let visits = [name, "a", name, "<-->\u{2028}\u{2029}"]
        .into_iter()
        .enumerate()
        .take(((x >> 12) % 5) as usize)
        .map(|(i, s)| (s, set(x >> (16 + i * 6))))
        .collect();
    compare_exclusions(
        if x & 512 != 0 { "items[3]" } else { "v2" },
        set(x),
        set(x >> 6),
        visits,
        record,
    );
}

fn probe_exclusions(out: &mut Vec<serde_json::Value>) {
    for mask in [
        0,
        1,
        64,
        4095,
        4096 + 4095,
        8192 + 4095,
        12288 + 4095,
        16384 + 4095,
        0xffff_ffff_ffff,
        0x75_483c_3bb2,
        0x3444_fff1,
    ] {
        exclusion_case(mask, "β\n\t\0\\\"✴", Some(out));
    }
}
