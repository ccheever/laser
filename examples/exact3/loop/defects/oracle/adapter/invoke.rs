fn io_error(kind: u32, path: &str, e: impl ToString) -> String {
    if bypass("io") {
        return String::new();
    }
    let reason = e.to_string();
    written(|dst| ffi::lo_defects_io(kind, path.as_bytes(), reason.as_bytes(), dst).unwrap())
}
fn identity(root: &Path, prior: Option<(&str, &str)>) -> Result<(String, String), String> {
    if bypass("identity") {
        return Err("bypass".into());
    }
    let until = Instant::now() + HELPER_LIMIT;
    let revision = capture(root, &["git", "rev-parse", "HEAD"], &[], Some(until))?;
    let (tree, _) = crate::gate::tree_id(root, Some(until))?;
    let head;
    let (expected, committed) = match prior {
        Some(values) => values,
        None => {
            head = capture(
                root,
                &["git", "rev-parse", "HEAD^{tree}"],
                &[],
                Some(Instant::now() + HELPER_LIMIT),
            )?;
            ("", head.as_str())
        }
    };
    let mut span = [0];
    let error = written(|dst| {
        ffi::lo_defects_identity(
            revision.as_bytes(),
            tree.as_bytes(),
            expected.as_bytes(),
            committed.as_bytes(),
            prior.is_none(),
            &mut span,
            dst,
        )
        .unwrap()
    });
    if !error.is_empty() {
        return Err(error);
    }
    Ok((view(revision.as_bytes(), span[0]).to_owned(), tree))
}

fn issues(errors: &[String], filtered: bool, count: usize) -> Result<(), String> {
    if bypass("issues") {
        return Err("bypass".into());
    }
    let mut text = vec![];
    let words: Vec<_> = errors.iter().map(|s| put(&mut text, s)).collect();
    let message = written(|dst| {
        ffi::lo_defects_issues(&words, &text, filtered, count.try_into().unwrap(), dst).unwrap()
    });
    if message.is_empty() {
        Ok(())
    } else {
        Err(message)
    }
}

fn destination(platform: Option<&str>, id: Option<&str>, record: Option<&str>) -> String {
    if bypass("path") {
        return String::new();
    }
    let flags = u32::from(platform.is_some())
        + 2 * u32::from(id.is_some())
        + 4 * u32::from(record.is_some());
    written(|dst| {
        ffi::lo_defects_path(
            platform.unwrap_or("").as_bytes(),
            record.unwrap_or("").as_bytes(),
            flags,
            dst,
        )
        .unwrap()
    })
}

pub fn run(root: &Path, args: &[String]) -> Result<Value, String> {
    let [platform, id, record] = options(args)?;
    let interrupts = Interrupts::new().map_err(|e| io_error(0, "", e))?;
    let data = fs::read_to_string(root.join(literal(0))).map_err(|e| io_error(1, "", e))?;
    let mut table = decode(&data).map_err(|e| io_error(1, "", e))?;
    issues(&projected_shape(&table.fields, &table.text), false, 0)?;
    let rows = selected(&mut table, platform, id, false);
    issues(&[], id.is_some() || platform.is_some(), rows.len())?;
    let (revision, tree) = identity(root, None)?;
    let units = Units::load(root, Some(Instant::now() + Duration::from_secs(300)))?;
    let recorded = Timings::load(root)?;
    let (records, failures, interrupted, unavailable) = run_selected(
        root,
        &table,
        &rows,
        &units,
        &recorded,
        &interrupts,
        &revision,
        &tree,
    )?;
    let path = root.join(destination(platform, id, record));
    write_records(&path, &records, record.is_none())?;
    Ok(
        json!({"passed":failures.is_empty(),"records":records.len(),"record_path":path,
        "interrupted":interrupted,"unavailable_exit":unavailable,"failures":failures}),
    )
}
