fn entry_text(code: u32, kind: &str, detail: &str) -> String {
    let mut dst = vec![0; kind.len().saturating_add(detail.len()).saturating_add(160).min(u32::MAX as usize)];
    let n = cli_k::entries::cli_entry_text(code, kind.as_bytes(), detail.as_bytes(), &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}

fn check_app(
    plan: &Plan,
    app: &Path,
    render_bindings: bool,
    capture: CaptureSites,
) -> AppTermination {
    let source = entry_text(0, "", "");
    let (report, unplaced) = check_plan(
        plan, &app.join(&source), Check::with_render_bindings(plan, render_bindings),
    );
    let mut flags = vec![u8::from(unplaced.is_some())];
    let mut rows = vec![Some(EntryTermination {
        kind: "main", name: "app".into(), source, report,
    })];
    let mut errors: Vec<String> = match Manifest::read(app) {
        Ok(manifest) => crate::snapshot::inspect_entries(
            app, &manifest, capture, None, None,
            |name, entry, mapped| {
                let check = Check::with_render_bindings(&entry.plan, render_bindings);
                let mut report = summarize(&entry.plan, &check);
                flags.push(u8::from(check.has_warnings()) | (u8::from(mapped.is_some()) << 1));
                if let (true, Some(map)) = (check.has_warnings(), mapped) {
                    report.warnings = warnings(check, map);
                }
                rows.push(Some(EntryTermination {
                    kind: entry.declaration.kind(), name: name.into(),
                    source: entry.declaration.source().into(), report,
                }));
            },
        ).err().into_iter().flatten().map(|e| e.to_string()).collect(),
        Err(error) => vec![error],
    };
    let mut order = vec![0; rows.len()];
    let mut failed = vec![0; rows.len()+errors.len()];
    let count = cli_k::entries::cli_entry_table(
        &flags, errors.len().try_into().unwrap(), &mut order, &mut failed,
    ).unwrap();
    let refused = failed[..usize::try_from(count).unwrap()].iter().map(|&id| {
        let i = id as usize;
        if i == 0 {
            entry_text(1, "", unplaced.as_deref().unwrap())
        } else if i < rows.len() {
            let row = rows[i].as_ref().unwrap();
            entry_text(2, row.kind, &row.name)
        } else {
            std::mem::take(&mut errors[i - rows.len()])
        }
    }).collect();
    let entries = order.into_iter().map(|i| rows[i as usize].take().unwrap()).collect();
    AppTermination { entries, refused }
}
