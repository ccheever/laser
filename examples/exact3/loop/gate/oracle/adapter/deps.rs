    use std::io::{Error, ErrorKind};
    let mut dirs = fs::read_dir(build).into_iter().flatten().flatten();
    let mut profile = PathBuf::new();
    let mut lock = None;
    let mut error = None;
    let mut state = [0u64; 21];
    let mut reply = [0u64; 6];
    let mut action = 0;
    loop {
        let op = lo_abi::lo_gate_deps(action,limit as u64,&mut state,&reply).unwrap();
        if op == 0 {
            if let Some(reason) = error {
                let name = profile.file_name().unwrap().to_string_lossy();
                return Err(format!("prune-refused: {name}/{LOCK}: {reason}; retry when Cargo is idle"));
            }
            assert_eq!(state[11],0);
            return Ok(state[16] as usize);
        }
        action = 1;
        reply = [state[1],0,0,state[2],state[3],0];
        let effect = (|| -> std::io::Result<()> {
            match op {
                32 => if let Some(entry) = dirs.next() {
                    profile = entry.path();
                    reply[1] = lo_abi::lo_gate_profile(entry.file_name().as_encoded_bytes()).unwrap() as u64;
                },
                7 => reply[1] = fs::read_dir(profile.join("deps"))
                    .map_or(0,|d|d.take(state[6] as usize).count()) as u64,
                20 => before_lock(&profile),
                2 => lock = Some(open_lock(&profile.join(LOCK))?),
                11 => match lock.as_ref().unwrap().try_lock() {
                    Ok(()) => (),
                    Err(fs::TryLockError::WouldBlock) => {
                        reply[1] = 1;
                        reply[5] = deadline.saturating_duration_since(Instant::now())
                            .as_nanos().min(u64::MAX as u128) as u64;
                    }
                    Err(fs::TryLockError::Error(e)) => return Err(e),
                },
                33 => {
                    std::thread::sleep(Duration::from_nanos(state[6]));
                    if Instant::now() >= deadline {
                        return Err(Error::new(ErrorKind::TimedOut,"lock is busy at the discovery deadline"));
                    }
                }
                9 => match fs::remove_dir_all(profile.join("deps")) {
                    Ok(()) => (),
                    Err(e) if e.kind()==ErrorKind::NotFound => (),
                    Err(e) => {
                        let name = profile.file_name().unwrap().to_string_lossy();
                        return Err(Error::other(format!("cannot remove {name}/deps: {e}")));
                    }
                },
                5 => drop(lock.take()),
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(e) = effect {
            reply[2] = op as u64;
            error.get_or_insert(e);
        }
    }
