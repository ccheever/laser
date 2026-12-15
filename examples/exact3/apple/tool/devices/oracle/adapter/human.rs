pub(crate) fn command_args(buf: &[u8], n: u32) -> Result<Vec<&str>> {
    let frame = buf.get(..n as usize).ok_or("invalid simulator argument")?;
    let data = frame
        .strip_suffix(&[0])
        .ok_or("missing argument terminator")?;
    data.split(|b| *b == 0)
        .map(|s| std::str::from_utf8(s).map_err(|e| e.to_string().into()))
        .collect()
}

pub fn read_pool_udids() -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let Some(home) = std::env::var_os("HOME") else {
        return ids;
    };
    let Ok(entries) = fs::read_dir(Path::new(&home).join(".cache/exact3/simulator-pool-v1")) else {
        return ids;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if !device_ffi::at_pool_filename(name.as_encoded_bytes()).unwrap() {
            continue;
        }
        let Ok(bytes) = fs::read(entry.path()) else {
            continue;
        };
        let mut d = vec![0; bytes.len() + 4];
        let n = device_ffi::at_read_pool_udids(name.as_encoded_bytes(), &bytes, &mut d).unwrap();
        let Some(mut frame) = d.get(..n as usize) else {
            continue;
        };
        while !frame.is_empty() {
            let size = u32::from_le_bytes(frame[..4].try_into().unwrap()) as usize;
            ids.insert(
                std::str::from_utf8(&frame[4..4 + size])
                    .unwrap()
                    .to_string(),
            );
            frame = &frame[4 + size..];
        }
    }
    ids
}

pub fn list_available() -> Result<Vec<HumanSimulator>> {
    let mut d = [0; 128];
    let code = device_ffi::at_list_available(cfg!(target_os = "macos"), &mut d).unwrap();
    if code >> 32 != 0 {
        return Err(Failure::environment(
            String::from_utf8(d[..code as u32 as usize].to_vec()).unwrap(),
        ));
    }
    let text = simulator::simctl(&command_args(&d, code as u32)?)?;
    parse_available_simulators(&text, &read_pool_udids())
}

pub fn installed_on(booted: &[HumanSimulator], bundle_id: &str) -> BTreeSet<String> {
    let mut job = [0; 18];
    let mut done = Vec::new();
    let mut hits = vec![0; booted.len()];
    loop {
        assert_eq!(
            device_ffi::at_installed_on(
                &mut job,
                &done,
                cfg!(target_os = "macos"),
                booted.len().try_into().unwrap(),
                &mut hits
            )
            .unwrap(),
            0
        );
        if job[8] != 0 {
            break;
        }
        let sim = &booted[job[13] as usize];
        let r = simulator::simctl(&["get_app_container", &sim.udid, bundle_id]);
        done = job[9..13].to_vec();
        done.resize(8, 0);
        done[5] = r.is_err().into();
    }
    hits[..job[17] as usize]
        .iter()
        .map(|idx| booted[*idx as usize].udid.clone())
        .collect()
}

pub fn boot_and_raise(sim: &HumanSimulator) -> Result<()> {
    let mut job = [0; 17];
    let mut done = Vec::new();
    let mut reply = Vec::new();
    let mut failure = None;
    loop {
        assert_eq!(
            device_ffi::at_boot_and_raise(&mut job, &done, sim.is_booted(), &reply).unwrap(),
            0
        );
        if job[8] != 0 {
            return if job[4] != 0 {
                Err(failure.unwrap())
            } else {
                Ok(())
            };
        }
        done = job[9..13].to_vec();
        done.resize(8, 0);
        reply.clear();
        match job[2] {
            1 | 2 => {
                let res = if job[2] == 1 {
                    simulator::simctl(&["boot", &sim.udid])
                } else {
                    simulator::simctl(&["bootstatus", &sim.udid, "-b"])
                };
                if let Err(e) = res {
                    done[5] = 1;
                    reply = e.to_string().into_bytes();
                    failure = Some(e);
                }
            }
            3 => {
                reply = std::env::var_os("EXACT_SHOW_SIMULATOR")
                    .unwrap_or_default()
                    .into_encoded_bytes()
            }
            4 | 5 => {
                let mut cmd = Command::new("open");
                if job[2] == 4 {
                    cmd.args(["-a", "Simulator", "--args", "-CurrentDeviceUDID", &sim.udid]);
                } else {
                    cmd.arg(format!("devices://device/open?id={}", sim.udid));
                }
                done[5] = (!cmd
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .is_ok_and(|s| s.success()))
                .into();
            }
            _ => unreachable!(),
        }
    }
}

pub fn launch_interactive(
    sim: &HumanSimulator,
    publication: &Publication,
    url: &str,
) -> Result<Option<u32>> {
    launch_product(sim, publication, url)
}

#[doc(hidden)]
pub fn launch_product(
    sim: &HumanSimulator,
    publication: &crate::build::Product,
    url: &str,
) -> Result<Option<u32>> {
    let bundle = publication
        .bundle
        .to_str()
        .ok_or("stamped bundle path is not UTF-8")?;
    let mut d =
        vec![0; sim.udid.len() + bundle.len() + publication.identifier.len() + url.len() + 128];
    let mut response = String::new();
    for install in [true, false] {
        let n = device_ffi::at_launch_interactive(
            install,
            sim.udid.as_bytes(),
            bundle.as_bytes(),
            publication.identifier.as_bytes(),
            url.as_bytes(),
            &mut d,
        )
        .unwrap();
        response = simulator::simctl(&command_args(&d, n)?)?;
    }
    Ok(parse_launch_pid(&response))
}

pub fn spawn_log_stream(udid: &str, pid: Option<u32>) -> Result<Child> {
    let mut d = vec![0; udid.len() + 200];
    let n = device_ffi::at_spawn_log_stream(
        udid.as_bytes(),
        pid.is_some(),
        pid.unwrap_or_default(),
        &mut d,
    )
    .unwrap();
    Command::new("xcrun")
        .args(command_args(&d, n)?)
        .stdin(Stdio::null())
        .stdout(Stdio::from(std::io::stderr()))
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| Failure::environment(format!("cannot start simulator log stream: {e}")))
}
