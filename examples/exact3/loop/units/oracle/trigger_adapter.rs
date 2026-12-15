fn lo_check_triggers(root: &Path, units: &[Unit]) -> Result<(), String> {
    let rows: Vec<_> = units
        .iter()
        .flat_map(|u| u.paths.iter().map(|p| (&u.id, p)))
        .collect();
    let mut input = Vec::new();
    for (_, path) in &rows {
        input.extend_from_slice(&u32::try_from(path.len()).unwrap().to_le_bytes());
        input.extend_from_slice(path.as_bytes());
    }
    let mut state = [0; 18];
    let mut bytes = Vec::new();
    let mut reply = [0; 6];
    let mut action = 0;
    loop {
        #[cfg(test)]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("trigger_step") {
            return Ok(());
        }
        let op =
            lo_port::ffi::lo_units_trigger_step(action, 2, &input, &mut state, &mut bytes, &reply)
                .unwrap();
        action = 1;
        reply = [state[1], 0, 0, state[2], state[3], 0];
        match op {
            0 => break,
            1 => bytes.resize(state[6] as usize, 0),
            6 => {
                let start = state[7] as usize;
                let path = std::str::from_utf8(&input[start..start + state[8] as usize]).unwrap();
                if let Err(e) = std::fs::metadata(root.join(path)) {
                    reply[1] = u64::MAX;
                    reply[2] = e.raw_os_error().unwrap_or(-1) as u64;
                }
            }
            _ => panic!("unsupported trigger operation {op}"),
        }
    }
    if state[11] == 0 {
        return Ok(());
    }
    assert_eq!((state[11], state[15]), (1, 4));
    let mut errors = Vec::new();
    for index in bytes[..state[12] as usize].chunks_exact(4) {
        let (id, path) = rows[u32::from_le_bytes(index.try_into().unwrap()) as usize];
        #[cfg(test)]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("trigger_message") {
            continue;
        }
        let render = |dst: &mut [u8]| {
            lo_port::ffi::lo_units_trigger_message(id.as_bytes(), path.as_bytes(), dst).unwrap()
        };
        let size = render(&mut []);
        let mut msg = vec![0; size as usize];
        assert_eq!(render(&mut msg), size);
        errors.push(String::from_utf8(msg).unwrap());
    }
    Err(errors.join("\n"))
}

#[cfg(test)]
fn lo_trigger_contract() {
    let temp = tempfile::tempdir().unwrap();
    let units = [Unit {
        id: "q".into(),
        paths: vec![".".into(), "gone".into()],
        ..Default::default()
    }];
    assert_eq!(
        lo_check_triggers(temp.path(), &units).unwrap_err(),
        "q: path \"gone\" does not exist; correct or remove it"
    );
}
