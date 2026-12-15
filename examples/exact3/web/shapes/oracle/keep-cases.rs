fn keep_cases() {
    for flags in 0..8u32 {
        let selected = flags & 1 != 0;
        let flat = flags & 2 != 0;
        let scoped = flags & 4 != 0;
        let compute = if scoped { COMPUTE_SCOPED } else { COMPUTE };
        let parts = [
            KEPT.0,
            SAME_INPUTS.0,
            compute.0,
            REGION,
            "compute,members){",
            SAME_INPUTS.0,
            "version()",
            compute.0,
            "scopeCovered(identity,old,version,members)",
            "members()",
        ];
        for skip in 0..=parts.len() {
            for repeat in 0..=2 {
                let runtime = parts
                    .iter()
                    .enumerate()
                    .map(|(i, s)| s.repeat(if i == skip { repeat } else { 1 }))
                    .collect::<Vec<_>>()
                    .join("λ");
                let answer = match kept(selected, flat, runtime.clone(), scoped) {
                    Ok(v) => format!("O{v}"),
                    Err(e) => format!("E{e}"),
                };
                observe::record(
                    61,
                    &[selected as u32, flat as u32, scoped as u32],
                    &[&runtime],
                    &answer,
                );
            }
        }
        for source in ["", REGION, "foo\nfunction region(x"] {
            let answer = match kept(selected, flat, source.into(), scoped) {
                Ok(v) => format!("O{v}"),
                Err(e) => format!("E{e}"),
            };
            observe::record(
                61,
                &[selected as u32, flat as u32, scoped as u32],
                &[source],
                &answer,
            );
        }
    }
}
