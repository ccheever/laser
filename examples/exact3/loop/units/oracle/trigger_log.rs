fn lo_observe_exists(
    root: &Path,
    p: &str,
    observed: &std::cell::RefCell<Vec<(String, bool)>>,
) -> bool {
    let found = root.join(p).exists();
    observed.borrow_mut().push((p.to_string(), found));
    found
}

fn lo_trigger_log(units: &[Unit], observed: Vec<(String, bool)>, dead: &[String]) {
    use std::io::Write;
    let paths: Vec<_> = units
        .iter()
        .flat_map(|u| u.paths.iter().map(|p| (&u.id, p)))
        .collect();
    let line = serde_json::to_string(&(paths, observed, dead)).unwrap();
    let file = std::env::var_os("LOOP_TRIGGER_OBSERVATIONS").unwrap();
    let mut stream = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file)
        .unwrap();
    writeln!(stream, "{line}").unwrap();
}

#[test]
fn lo_trigger_cases() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::write(root.join("present"), "ok").unwrap();
    let mut units = Vec::new();
    lo_observe_triggers(root, &units);
    for (i, p) in [
        ".",
        "",
        "..missing",
        "present",
        "missing",
        "present/below",
        "below/..",
        "cafe\u{301}",
        "é🍏",
        "quote\"\\'\0\n\t\r",
        "x\u{7f}\u{85}\u{a0}\u{202e}\u{10ffff}",
    ]
    .iter()
    .enumerate()
    {
        units.push(Unit {
            id: format!("r-{i}"),
            paths: vec![p.to_string()],
            ..Default::default()
        });
        lo_observe_triggers(root, &units);
    }
    let paths = (0u32..=260)
        .map(|i| format!("!{}", char::from_u32(i).unwrap()))
        .collect();
    lo_observe_triggers(
        root,
        &[Unit {
            id: "id".into(),
            paths,
            ..Default::default()
        }],
    );
}
