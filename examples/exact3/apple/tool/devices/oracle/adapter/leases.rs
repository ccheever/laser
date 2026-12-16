pub fn record_lease(
    path: &std::path::Path,
    holder: &str,
    device: Option<&str>,
) -> std::result::Result<(), String> {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let mut d = vec![0; 6 * (holder.len() + device.unwrap_or("").len()) + 128];
    let n = device_ffi::at_record_lease(
        holder.as_bytes(),
        device.unwrap_or("").as_bytes(),
        device.is_some(),
        std::process::id(),
        now,
        &mut d,
    )
    .unwrap();
    fs::write(path, &d[..n as usize]).map_err(|e| e.to_string())
}

pub fn claim_lease(path: &std::path::Path, holder: &str) -> std::result::Result<fs::File, String> {
    let mut job = [0; 18];
    let mut done = Vec::new();
    let mut file = None;
    let mut error = String::new();
    loop {
        assert_eq!(device_ffi::at_claim_lease(&mut job, &done).unwrap(), 0);
        if job[8] != 0 {
            return if job[4] == 0 {
                Ok(file.unwrap())
            } else {
                Err(error)
            };
        }
        done = job[9..13].to_vec();
        done.resize(8, 0);
        let r = match job[2] {
            1 => fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .map(|f| {
                    file = Some(f);
                    done[6] = 1;
                })
                .map_err(|e| e.to_string()),
            2 => {
                let held = fs::read(path);
                let bytes = held.as_deref().unwrap_or_default();
                let name = path.display().to_string();
                let mut buf = vec![0; bytes.len() + name.len() + error.len() + 128];
                let n = device_ffi::at_lease_refusal(
                    name.as_bytes(),
                    error.as_bytes(),
                    bytes,
                    held.is_ok(),
                    &mut buf,
                )
                .unwrap();
                error = String::from_utf8(buf[..n as usize].to_vec()).unwrap();
                Ok(())
            }
            3 => record_lease(path, holder, None),
            4 => fs::remove_file(path).map_err(|e| e.to_string()),
            5 => Ok(drop(file.take())),
            _ => unreachable!(),
        };
        if let Err(e) = r {
            done[5] = 1;
            if job[4] == 0 {
                error = e;
            }
        }
    }
}

pub fn leases(root: &std::path::Path) -> std::result::Result<Vec<Value>, String> {
    lease_rows(root, None)
}

fn lease_part(raw: &[u8], done: bool, list: &mut Vec<u8>) -> std::result::Result<(), String> {
    let mut d = Vec::new();
    let initial = raw.len().saturating_add(256).min(u32::MAX as usize);
    d.try_reserve_exact(initial)
        .map_err(|_| "lease storage refused")?;
    d.resize(initial, 0);
    loop {
        let code = device_ffi::at_lease_output(raw, list.is_empty(), done, &mut d).unwrap();
        if code == u64::MAX {
            let next = d.len().saturating_mul(2).min(u32::MAX as usize);
            if next == d.len() {
                return Err("lease storage refused".into());
            }
            d.try_reserve_exact(next - d.len())
                .map_err(|_| "lease storage refused")?;
            d.resize(next, 0);
            continue;
        }
        d.truncate(code as u32 as usize);
        if code >> 32 != 0 {
            return Err(String::from_utf8(d).unwrap());
        }
        list.extend_from_slice(&d);
        return Ok(());
    }
}

fn lease_rows(
    root: &std::path::Path,
    mut printed: Option<&mut Vec<u8>>,
) -> std::result::Result<Vec<Value>, String> {
    let mut entries = fs::read_dir(root).map_err(|e| e.to_string())?;
    let mut leases = Vec::new();
    let mut path = PathBuf::new();
    let mut job = [0; 18];
    let mut done = Vec::new();
    let mut error = String::new();
    loop {
        assert_eq!(device_ffi::at_leases(&mut job, &done).unwrap(), 0);
        if job[8] != 0 {
            if job[4] != 0 {
                return Err(error);
            }
            if let Some(list) = printed {
                lease_part(&[], true, list)?;
            }
            return Ok(leases);
        }
        done = job[9..13].to_vec();
        done.resize(8, 0);
        let r = match job[2] {
            1 => entries
                .next()
                .transpose()
                .map_err(|e| e.to_string())
                .map(|entry| {
                    if let Some(entry) = entry {
                        path = entry.path().join("lease.json");
                        done[4] = 1;
                        done[6] = 1;
                    }
                }),
            2 => {
                done[4] = path.is_file().into();
                Ok(())
            }
            3 => fs::read(&path).map_err(|e| e.to_string()).and_then(|v| {
                match printed.as_deref_mut() {
                    Some(list) => lease_part(&v, false, list),
                    None => native_value(&v).map(|v| leases.push(v)),
                }
            }),
            _ => unreachable!(),
        };
        if let Err(e) = r {
            done[5] = 1;
            error = e;
        }
    }
}

pub fn leases_command() {
    let args = std::env::args().skip(1).take(3).collect::<Vec<_>>();
    let mut d = [0; 64];
    let n = device_ffi::at_leases_command(
        args.first().map_or(b"".as_slice(), |s| s.as_bytes()),
        args.len() as u32,
        &mut d,
    )
    .unwrap();
    let mut bytes = Vec::new();
    let result = if n == 0 {
        lease_rows(std::path::Path::new(&args[1]), Some(&mut bytes))
    } else {
        Err(String::from_utf8(d[..n as usize].to_vec()).unwrap())
    };
    match result {
        Ok(_) => println!("{}", std::str::from_utf8(&bytes).unwrap()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}
