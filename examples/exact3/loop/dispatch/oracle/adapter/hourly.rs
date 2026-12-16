    // Loan handles to the K job. The typed callback results stay here
    // while a request is outstanding. K chooses the next operation.
    let mut state = [0u64; 24];
    let mut bytes = [0u8; 128];
    let mut input = [0u8; 16];
    input[..8].copy_from_slice(&(pruning as u64).to_le_bytes());
    input[8..].copy_from_slice(&(only.len() as u64).to_le_bytes());
    let mut path = root.to_owned();
    let mut lock = None;
    let mut catalog = None;
    let mut chosen = None;
    let mut load = Some(load_timings);
    let mut recorded = Timings::default();
    let mut layout = None;
    let mut capacity = None;
    let mut live = None;
    let mut directory = None;
    let mut failure = None;
    let mut result = None;
    let advance = lo_port::binding::ffi::lo_dispatch_step;
    let mut op = advance(0, 4, &input, &mut state, &mut bytes, &[]).unwrap();
    lo_port::hit("hourly");
    while op != 0 {
        let mut reply = [state[1], 0, 0, state[2], state[3], 0];
        let effect = (|| -> Result<(), String> {
            match (op, state[4]) {
                (20, 1) => path = root.canonicalize().map_err(|e| e.to_string())?,
                (11, 2) => {
                    lock = Some(storage::lock(&path)?);
                    reply[3] = 1;
                    reply[4] = 1;
                }
                (20, 3) => catalog = Some(Units::load(&path, Some(Instant::now() + Duration::from_secs(300)))?),
                (20, 4) => {
                    let units = catalog.as_ref().unwrap();
                    let selection = subset::Selection::tiered(commands_in(units, platform, tier), tier)
                        .select(units, platform, only)?;
                    reply[1] = selection.commands.len() as u64;
                    chosen = Some(selection);
                }
                (20, 5) => recorded = load.take().unwrap()(&path)?,
                (20, 6) => {
                    let selection = chosen.as_ref().unwrap();
                    let mut dispatch = Dispatch::with_timings(&path, catalog.as_ref().unwrap(),
                        &selection.commands, std::mem::take(&mut recorded));
                    dispatch.label = selection.label();
                    directory = Some(cache.join(selection.record_directory()));
                    layout = Some(dispatch);
                }
                (20, 7) => capacity = Some(worker_settings()?),
                (20, 8) => live = Some(live_targets(&path, catalog.as_ref().unwrap(), platform, &Tier::EVERY)),
                (20, 9) => storage::prune_before_run(&path, cache, catalog.as_ref().unwrap(),
                    live.as_ref().unwrap(), pruning)?,
                (20, 10) => storage::check_free_space(&path, minimum_free)?,
                (20, 11) => {
                    let slots = capacity.take().unwrap();
                    let jobs = layout.take().unwrap();
                    result = Some(record_run(&path, directory.as_ref().unwrap(), catalog.as_ref().unwrap(),
                        chosen.take().unwrap(), slots, |root, units, commands, start, class| {
                            dispatch(root, units, commands, start, slots, class, jobs)
                        })?);
                }
                (5, 13) => drop(lock.take().unwrap()),
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(message) = effect {
            failure.get_or_insert(message);
            reply[2] = 1;
        }
        op = advance(1, 4, &[], &mut state, &mut bytes, &reply).unwrap();
    }
    assert!(lock.is_none());
    match state[11] {
        0 => { assert_eq!(state[23] != 0, result.is_some()); Ok(result) }
        1 => Err(failure.unwrap_or_else(|| String::from_utf8(bytes[..state[12] as usize].to_vec()).unwrap())),
        _ => unreachable!(),
    }
