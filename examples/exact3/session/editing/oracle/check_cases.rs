#[cfg(not(adapted))]
include!("stock_publication.rs");
#[cfg(adapted)]
include!("publication_projection.rs");
#[cfg(not(adapted))]
include!("stock_check.rs");
#[cfg(adapted)]
include!("check_adapter.rs");

fn check_cases() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().canonicalize().unwrap();
    let entry = app.join("app.contract");
    let badge = "component Badge\n  view\n    text \"Imported\" testId=\"x\"\n";
    std::fs::write(app.join("badge.contract"), badge).unwrap();
    let imported = "use Badge from \"./badge.contract\"\ncomponent App\n  view\n    column\n      Badge()\n      Badge()\n";
    let companion =
        "component App\n  view\n    view testId=\"x\" position=\"absolute\" wrap-flow=\"both\"\n";
    let ordinary = "component App\n  view\n    text \"A\" testId=\"x\" opacity=1\n";
    for (text, id, prop, next) in [
        (ordinary, "x", "opacity", Some("0.5")),
        (ordinary, "lost", "opacity", Some("0.5")),
        (ordinary, "x", "opacity", Some("x")),
        (ordinary, "x", "opacity", None),
        (companion, "x", "position", None),
        (imported, "x", "opacity", Some("0.5")),
        (
            "component App\n  view\n    text \"unfinished",
            "x",
            "opacity",
            Some("0.5"),
        ),
    ] {
        std::fs::write(&entry, text).unwrap();
        for host in [None, Some("Browser")] {
            let probe = locate_in_with(
                &app,
                id.into(),
                prop,
                next.map_or(StyleChange::Remove, StyleChange::from),
                &[],
                None,
                host,
            );
            let failure_stage = match probe {
                Err(_) => "location",
                Ok(edit) if edit.entry_only().is_err() => "entry",
                Ok(_) => "compile",
            };
            let change = next.map_or(StyleChange::Remove, StyleChange::from);
            let result = if let Some(h) = host {
                check_in_capture(&app, h, id, prop, change)
            } else {
                check(&app, id, prop, change)
            };
            let reply = match result {
                Ok(edit) => serde_json::json!([
                    "ok",
                    edit.path.strip_prefix(&app).unwrap(),
                    edit.after,
                    edit.diff,
                    edit.cut.start,
                    edit.cut.end
                ]),
                Err(reason) => {
                    serde_json::json!([
                        failure_stage,
                        reason.message().replace(app.to_str().unwrap(), "<app>"),
                        reason.diagnostic().id
                    ])
                }
            };
            println!(
                "{}",
                serde_json::json!(["check", text, id, prop, next, host, reply])
            );
        }
    }
}
