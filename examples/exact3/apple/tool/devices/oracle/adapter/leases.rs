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
    let mut entries = fs::read_dir(root).map_err(|e| e.to_string())?;
    let mut leases = Vec::new();
    let mut path = PathBuf::new();
    let mut job = [0; 18];
    let mut done = Vec::new();
    let mut error = String::new();
    loop {
        assert_eq!(device_ffi::at_leases(&mut job, &done).unwrap(), 0);
        if job[8] != 0 {
            return if job[4] == 0 { Ok(leases) } else { Err(error) };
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
            3 => fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|v| serde_json::from_slice(&v).map_err(|e| e.to_string()))
                .map(|v| leases.push(v)),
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
    let result = if n == 0 {
        leases(std::path::Path::new(&args[1]))
    } else {
        Err(String::from_utf8(d[..n as usize].to_vec()).unwrap())
    };
    match result {
        Ok(leases) => println!("{}", serde_json::to_string(&leases).unwrap()),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}
