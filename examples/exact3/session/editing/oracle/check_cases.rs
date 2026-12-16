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

pub fn timing_probes() {
    let scratch = tempfile::tempdir().unwrap();
    let app = scratch.path().canonicalize().unwrap();
    let path = app.join("app.contract");
    let source = "component App\n  view\n    text \"Hé\" testId=\"x\" opacity=1\n";
    std::fs::write(&path, source).unwrap();
    let log = PathBuf::from(std::env::var_os("EXACT_WEB_EDIT_TIMING").unwrap());
    let observe = |kind: u32, enabled: bool, ok: bool, size: usize| {
        let events = std::fs::read_to_string(&log).unwrap_or_default();
        let rows = events
            .lines()
            .map(|line| {
                let row: serde_json::Value = serde_json::from_str(line).unwrap();
                assert!(row["ms"].is_number() && row["end"].is_number());
                serde_json::json!([row["stage"], row["work"]])
            })
            .collect::<Vec<_>>();
        println!(
            "{}",
            serde_json::json!(["timing", kind, enabled, ok, size, rows])
        );
        std::fs::write(&log, "").unwrap();
    };
    for enabled in [true, false] {
        for id in ["x", "missing"] {
            let item = locate(&app, id.into(), "opacity", "0.5", enabled);
            observe(
                0,
                enabled,
                item.is_ok(),
                item.as_ref().map_or(0, |edit| edit.after.len()),
            );
        }
    }
    let edit = locate(&app, "x".into(), "opacity", "0.5", false).unwrap();
    for mapped in [true, false] {
        for accepted in [true, false] {
            let item = compile(&edit, mapped, |_, _| {
                if accepted {
                    Ok(())
                } else {
                    Err(contract::CompileError {
                        pass: "parse",
                        id: "syntax".into(),
                        message: "broken".into(),
                        span: Span::point(1, 1),
                        file: None,
                        related: Box::default(),
                    })
                }
            });
            observe(
                if mapped { 2 } else { 1 },
                true,
                item.is_ok(),
                edit.after.len(),
            );
        }
    }
}

fn timing_cases() {
    let scratch = tempfile::tempdir().unwrap();
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("timing")
        .env("EXACT_WEB_EDIT_TIMING", scratch.path().join("timing.jsonl"))
        .output()
        .unwrap();
    eprint!("{}", String::from_utf8_lossy(&result.stderr));
    assert!(result.status.success());
    print!("{}", String::from_utf8(result.stdout).unwrap());
}
