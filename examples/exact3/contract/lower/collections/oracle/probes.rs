pub fn probes(rows: &mut std::collections::BTreeSet<String>) {
    // Evaluate the checked u32 arithmetic used by the unmodified helpers.
    // Avoid allocating a source fixture proportional to these control counts.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let chunk = u32::MAX / 13 * 3;
    for n in [
        chunk - 1,
        chunk,
        chunk + 1,
        chunk + 2,
        chunk + 3,
        u32::MAX / 3,
        u32::MAX / 3 + 1,
        u32::MAX - 2,
        u32::MAX - 1,
        u32::MAX,
    ] {
        let descriptor = std::panic::catch_unwind(|| within_descriptor_bound(Work::default(), n))
            .map(u32::from)
            .unwrap_or(5);
        let admission = std::panic::catch_unwind(|| within_admission_bound(u32::MAX, n))
            .map(u32::from)
            .unwrap_or(5);
        rows.insert(serde_json::json!(["overflow", n, descriptor, admission]).to_string());
    }
    std::panic::set_hook(hook);
    for n in [0, 1, 2, 3, 11] {
        rows.insert(serde_json::json!(["fixture", n, source(n)]).to_string());
    }
    for controls in [0, 1, 2, 3, 32, 64, 256] {
        let mut w = Work {
            declaration: 1,
            schema_fields: 4,
            bounded_sites: controls,
            argument_fields: 0,
            status_slots: 3 + 2 * controls,
            status_reads: controls,
            window: 1,
            sites: controls,
            encodes: 1,
        };
        for i in 0..controls {
            w.argument_fields += [3, 4, 6][(i % 3) as usize];
        }
        let mut words = [
            w.declaration,
            w.schema_fields,
            w.bounded_sites,
            w.argument_fields,
            w.status_slots,
            w.status_reads,
            w.window,
            w.sites,
            w.encodes,
        ];
        for i in 0..=9 {
            if i < 9 {
                words[i] += 1
            }
            let [declaration, schema_fields, bounded_sites, argument_fields, status_slots, status_reads, window, sites, encodes] =
                words;
            let sample = Work {
                declaration,
                schema_fields,
                bounded_sites,
                argument_fields,
                status_slots,
                status_reads,
                window,
                sites,
                encodes,
            };
            let visits = controls * 3 + u32::from(i < 9);
            rows.insert(
                serde_json::json!([
                    "bound",
                    controls,
                    words,
                    visits,
                    within_descriptor_bound(sample, controls),
                    within_admission_bound(visits, controls)
                ])
                .to_string(),
            );
            if i < 9 {
                words[i] -= 1
            }
        }
    }
}

pub fn filter(plan: &CollectionPlan, rows: &mut std::collections::BTreeSet<String>) {
    let offsets: Vec<_> = plan
        .declaration()
        .sites
        .iter()
        .map(|s| s.argument.offset)
        .collect();
    if offsets.len() <= 16 {
        rows.insert(serde_json::json!(["filter", offsets, seeded_filter_visits(plan)]).to_string());
    }
}
