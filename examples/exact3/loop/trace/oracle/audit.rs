// Imported into the scratch crate at the visibility of the original.
#[cfg(test)]
pub(crate) fn refusals(
    units: &Units,
    inputs: &Inputs,
    changed: &[String],
    previous: impl FnOnce() -> Result<String, String>,
    work: &Work,
) -> Result<Vec<String>, String> {
    let mut base = None;
    let before = work.counts();
    let answer = stock_refusals(
        units,
        inputs,
        changed,
        || {
            let value = previous();
            base = Some(value.clone());
            value
        },
        work,
    );
    let after = work.counts();
    if let Ok(path) = std::env::var("TRACE_AUDIT") {
        let projection = |data: &[u8]| -> Result<Vec<_>, String> {
            Ok(parse(data)?
                .into_iter()
                .map(|r| {
                    let valid = r.recording == r.recording();
                    (r.id, r.command, r.build_prepare, r.provisional, valid)
                })
                .collect())
        };
        let rows = inputs.get(FILE).map(|x| projection(x.bytes().unwrap()));
        let old = base.map(|x| {
            x.and_then(|text| {
                if text.is_empty() {
                    Ok(vec![])
                } else {
                    projection(text.as_bytes())
                }
            })
        });
        let line = json!({
            "changed":changed,"commands":macos_identities(units),"rows":rows,
            "previous":old,"answer":answer,"seed":work.seed_apple_trace_scans,
            "counts":[after.apple_trace_files-before.apple_trace_files,
                after.apple_trace_rows-before.apple_trace_rows,
                after.apple_trace_rename_visits-before.apple_trace_rename_visits]
        });
        let mut file = fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap();
        writeln!(file, "{line}").unwrap();
    }
    answer
}

#[cfg(test)]
#[test]
fn observe_trace_capture() {
    let mut answers = vec![];
    for (events, reserved) in [
        ("", None),
        ("list \n", Some(1)),
        ("list X", Some(0)),
        (
            "bogus\r\nboot A\r\nboot A\nboot B\nshutdown A\nboot C\ndelete B\nlist \n",
            None,
        ),
        ("boot A\nshutdown A\nboot B\ndelete B\nboot C", None),
        ("boot A\nboot B\ndelete B\nboot C\nboot D\n", Some(2)),
        ("boot a\r\nboot a\n", Some(4)),
        (" create ignored\ncreate A B\n", None),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let target = root.join("target");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("old"), "old").unwrap();
        fs::write(target.join("changed"), "x").unwrap();
        fs::write(target.join("same"), "same").unwrap();
        let mut guard = Guard::new(root, &target, false, 1).unwrap();
        let capture =
            Capture::begin(root, &mut guard, "row".into(), ("true".into(), None)).unwrap();
        fs::write(guard.simctl_trace.as_ref().unwrap(), events).unwrap();
        fs::write(target.join("changed"), "longer").unwrap();
        fs::remove_file(target.join("old")).unwrap();
        fs::write(target.join("new"), "new").unwrap();
        fs::create_dir_all(guard.directory().join("products")).unwrap();
        fs::write(guard.directory().join("products/item"), "product").unwrap();
        fs::write(guard.directory().join("excluded"), "hidden").unwrap();
        let row = capture.finish(root, reserved).unwrap();
        answers.push(json!([events, reserved, row]));
    }
    fs::write(
        std::env::var("TRACE_CAPTURE").unwrap(),
        serde_json::to_vec(&answers).unwrap(),
    )
    .unwrap();
}
