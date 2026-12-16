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

// Storage only. K chooses the slot and the lengths of its three loans.
// The process transfers the raw check buffer without another copy.
#[derive(Default)]
struct Loan {
    words: [u64; 5],
    payload: Vec<u8>,
    check: Vec<u8>,
}

fn capture_output(
    slot: &mut Loan,
    phase: u32,
    flags: u32,
    code: i32,
    unavailable: i32,
    log: &str,
    check: Option<Vec<u8>>,
    cleanup: Option<&str>,
) {
    if bypass("capture") {
        return;
    }
    slot.check = check.unwrap_or_default();
    let flags = flags + 128 * u32::from(cleanup.is_some());
    slot.payload.resize(128, 0);
    loop {
        let n = ffi::lo_defects_capture(
            phase,
            flags,
            code,
            unavailable,
            log.as_bytes(),
            &slot.check,
            cleanup.unwrap_or_default().as_bytes(),
            &mut slot.words,
            &mut slot.payload,
        )
        .unwrap();
        let need = u32::try_from(n).unwrap() as usize;
        if need <= slot.payload.len() {
            slot.payload.truncate(need);
            return;
        }
        slot.payload.resize(need, 0);
    }
}

fn emit(
    request: u32,
    row: &[u64],
    text: &[u8],
    revision: &str,
    tree: &str,
    slot: &Loan,
) -> ([u64; 5], Vec<u8>, String) {
    if bypass("emit") {
        return ([0; 5], vec![], String::new());
    }
    let mut answer = [0; 5];
    let mut scratch = vec![0; 512];
    let mut reason = vec![0; 128];
    let mut record = vec![0; 512];
    loop {
        let status = ffi::lo_defects_emit(
            request,
            row,
            text,
            revision.as_bytes(),
            tree.as_bytes(),
            &slot.words,
            &slot.payload,
            &slot.check,
            &mut answer,
            &mut scratch,
            &mut reason,
            &mut record,
        )
        .unwrap();
        if status == 0 {
            reason.truncate(answer[1] as usize);
            record.truncate(answer[2] as usize);
            return (answer, record, String::from_utf8(reason).unwrap());
        }
        assert_eq!(status, 1);
        for (loan, &n) in [&mut scratch, &mut reason, &mut record]
            .into_iter()
            .zip(&answer)
        {
            loan.resize(loan.len().max(u32::try_from(n).unwrap() as usize), 0);
        }
    }
}

fn run_selected(
    root: &Path,
    table: &Projection,
    rows: &[[u32; 2]],
    units: &Units,
    recorded: &Timings,
    interrupts: &Interrupts,
    revision: &str,
    tree: &str,
) -> Result<(Vec<Vec<u8>>, Vec<Value>, bool, Option<i32>), String> {
    let input: Vec<_> = rows.iter().flat_map(|x| x[1].to_le_bytes()).collect();
    let mut state = [0; 24];
    let mut cache = vec![0; rows.len()];
    let mut loans = Vec::new();
    loans.resize_with(rows.len(), Loan::default);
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
        let row = table.row(rows[state[17] as usize][0]);
        let name = view(&table.text, row[3]);
        let slot = &mut loans[state[5] as usize];
        if flag == 1 {
            match candidate(units, name, false) {
                Err(e) => capture_output(slot, 4, 0, 0, 0, &e, None, None),
                Ok(unit) => {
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
                        view(&table.text, row[2]),
                        limits,
                        interrupts,
                        slot,
                    );
                }
            }
        }
        let (answer, record, reason) = emit(flag as u32, row, &table.text, revision, tree, slot);
        records.push(record);
        if answer[3] != 4 {
            failures.push(json!({"id":view(&table.text,row[0]),"unit":name,"status":literal(answer[3] as u32),"reason":reason}));
        }
        op = advance(&mut cache, 3, &input, &mut state, answer[3], 0, answer[4]);
    }
    assert_eq!(state[11], 0);
    let code = (state[20] != u64::MAX).then_some(state[20] as i32);
    Ok((records, failures, state[18] != 0, code))
}

fn write_records(path: &Path, records: &[Vec<u8>], default_path: bool) -> Result<(), String> {
    let size = records.iter().map(|line| line.len() as u64).sum::<u64>();
    let input = [u64::from(default_path).to_le_bytes(), size.to_le_bytes()].concat();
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
                4 => {
                    for line in records {
                        file.as_mut().unwrap().write_all(line)?;
                    }
                }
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
    assert_eq!(state[12], size);
    Ok(())
}
