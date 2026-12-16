fn advance(
    cache: &mut [u8],
    operation: u32,
    input: &[u8],
    state: &mut [u64; 24],
    result: u64,
    error: u64,
    code: u64,
) -> u32 {
    if bypass("step") {
        return 0;
    }
    let reply = [state[1], result, error, state[2], state[3], code];
    ffi::lo_defects_step(
        (state[1] != 0).into(),
        operation,
        input,
        state,
        cache,
        &reply,
    )
    .unwrap()
}

fn step(
    operation: u32,
    input: &[u8],
    state: &mut [u64; 24],
    result: u64,
    error: u64,
    code: u64,
) -> u32 {
    advance(&mut [], operation, input, state, result, error, code)
}

fn run_selected(
    root: &Path,
    table: &Table,
    rows: &[[u32; 2]],
    units: &Units,
    recorded: &Timings,
    interrupts: &Interrupts,
    revision: &str,
    tree: &str,
) -> Result<(Vec<Record>, Vec<Value>, bool, Option<i32>), String> {
    let input: Vec<_> = rows.iter().flat_map(|x| x[1].to_le_bytes()).collect();
    let mut state = [0; 24];
    let mut cache = vec![0; rows.len()];
    let mut runs: Vec<Option<Result<UnitRun, String>>> = (0..rows.len()).map(|_| None).collect();
    let mut records = vec![];
    let mut failures = vec![];
    let mut op = advance(&mut cache, 3, &input, &mut state, 0, 0, 0);
    while op != 0 {
        assert_eq!(op, 20);
        let flag = state[4];
        if flag == 4 {
            identity(root, Some((revision, tree)))?;
            op = advance(&mut cache, 3, &input, &mut state, 0, 0, 0);
            continue;
        }
        let i = state[17] as usize;
        let row = &table.defect[rows[i][0] as usize];
        let first = state[5] as usize;
        if flag == 1 {
            runs[i] = Some(candidate(units, row, false).map(|unit| {
                let command = super::Command {
                    units: vec![unit.id.clone()],
                    command: crate::gate::text(unit),
                    ..Default::default()
                };
                let limits = Limits::for_row(&command, Some(unit), recorded);
                execute_unit(
                    root,
                    &units.targets,
                    unit,
                    &row.platform,
                    limits,
                    interrupts,
                )
            }));
        }
        let (tag, run, reason) = match if flag == 3 {
            None
        } else {
            runs[first].as_ref()
        } {
            None => (8, None, Some(literal(9))),
            Some(Err(e)) => (5, None, Some(e.clone())),
            Some(Ok(r)) => {
                let (status, reason) = judge(row, r);
                let tag = match status {
                    QUALIFIED => 4,
                    "refused" => 5,
                    "interrupted" => 6,
                    "unavailable" => 7,
                    _ => unreachable!(),
                };
                (tag, Some(r), reason)
            }
        };
        let status = literal(tag);
        if let Some(reason) = reason {
            failures.push(json!({"id":row.id,"unit":row.unit,"status":status,"reason":reason}));
        }
        let prefix = row.witness_prefix();
        records.push(Record {
            id: row.id.clone(),
            unit: row.unit.clone(),
            seed: row.seed.clone(),
            platform: row.platform.clone(),
            status,
            witness: run.and_then(|r| witness(r.check_bytes.as_deref()?, &prefix, &row.expect)),
            exit: run.and_then(|r| r.exit),
            revision: revision.into(),
            tree: tree.into(),
            output_sha256: run.and_then(|r| r.digest.clone()),
        });
        let mut code = run
            .and_then(|r| r.unavailable)
            .map_or(u64::MAX, |v| v as u32 as u64);
        if run.is_none() {
            code = u64::MAX - 1;
        }
        op = advance(&mut cache, 3, &input, &mut state, tag as u64, 0, code);
    }
    assert_eq!(state[11], 0);
    let code = (state[20] != u64::MAX).then_some(state[20] as i32);
    Ok((records, failures, state[18] != 0, code))
}

fn record(row: &Record) -> String {
    if bypass("record") {
        return String::new();
    }
    let mut text = vec![];
    let mut fields = [u64::MAX; 10];
    for (i, s) in [
        Some(&row.id),
        Some(&row.unit),
        Some(&row.seed),
        Some(&row.platform),
        Some(&row.status),
        row.witness.as_ref(),
        None,
        Some(&row.revision),
        Some(&row.tree),
        row.output_sha256.as_ref(),
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(value) = s {
            fields[i] = put(&mut text, value)
        }
    }
    if let Some(code) = row.exit {
        fields[6] = code as u32 as u64
    }
    written(|dst| ffi::lo_defects_record(&fields, &text, dst).unwrap())
}

fn write_records(path: &Path, records: &[Record], default_path: bool) -> Result<(), String> {
    let body = records.iter().map(record).collect::<String>();
    let input = [
        u64::from(default_path).to_le_bytes(),
        (body.len() as u64).to_le_bytes(),
    ]
    .concat();
    let mut state = [0; 24];
    let mut file = None;
    let mut error = None;
    let mut op = step(4, &input, &mut state, 0, 0, 0);
    while op != 0 {
        let effect = (|| -> Result<(), Box<dyn std::error::Error>> {
            let parent = path.parent().ok_or("choose a file path")?;
            match op {
                18 => fs::create_dir_all(parent)?,
                2 => file = Some(tempfile::NamedTempFile::new_in(parent)?),
                4 => file.as_mut().unwrap().write_all(body.as_bytes())?,
                8 => {
                    let tmp = file.take().unwrap();
                    let persisted = if state[4] == 1 {
                        tmp.persist(path)
                    } else {
                        tmp.persist_noclobber(path)
                    };
                    if let Err(e) = persisted {
                        let reason = e.to_string();
                        file = Some(e.file);
                        return Err(reason.into());
                    }
                }
                9 => drop(file.take()),
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(e) = &effect {
            error.get_or_insert_with(|| e.to_string());
        }
        op = step(4, &input, &mut state, 0, effect.is_err().into(), 0);
    }
    if let Some(e) = error {
        return Err(io_error(2, &path.to_string_lossy(), e));
    }
    assert_eq!(state[12], body.len() as u64);
    Ok(())
}
