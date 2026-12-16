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
    let ids = BTreeSet::new();
    let Some(home) = std::env::var_os("HOME") else {
        return ids;
    };
    let Ok(entries) = fs::read_dir(Path::new(&home).join(".cache/exact3/simulator-pool-v1")) else {
        return ids;
    };
    let mut frames = Vec::new();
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
        if let Some(data) = d.get(..n as usize) {
            frames.extend_from_slice(data);
        }
    }
    let mut merged = vec![0; frames.len()];
    let n = device_ffi::at_pool_merge(&frames, &mut merged).unwrap();
    materialize_ids(&merged[..n as usize])
}

fn materialize_ids(mut frame: &[u8]) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    while !frame.is_empty() {
        ids.insert(take_field(&mut frame));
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
        let mut buf = vec![0; sim.udid.len() + bundle_id.len() + 64];
        let n = device_ffi::at_human_args(0, sim.udid.as_bytes(), bundle_id.as_bytes(), &mut buf)
            .unwrap();
        let r = command_args(&buf, n).and_then(|args| simulator::simctl(&args));
        done = job[9..13].to_vec();
        done.resize(8, 0);
        done[5] = r.is_err().into();
    }
    let mut bytes = Vec::new();
    for sim in booted {
        bytes.extend_from_slice(&u32::try_from(sim.udid.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(sim.udid.as_bytes());
    }
    let mut out = vec![0; bytes.len()];
    let n = device_ffi::at_devices_installed_set(
        &bytes,
        cfg!(target_os = "macos"),
        &hits[..job[17] as usize],
        &mut out,
    )
    .unwrap();
    materialize_ids(&out[..n as usize])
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
                let mut buf = vec![0; sim.udid.len() + 96];
                let n =
                    device_ffi::at_human_args(job[2], sim.udid.as_bytes(), &[], &mut buf).unwrap();
                let res = simulator::simctl(&command_args(&buf, n)?);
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
                let mut buf = vec![0; sim.udid.len() + 96];
                let n =
                    device_ffi::at_human_args(job[2], sim.udid.as_bytes(), &[], &mut buf).unwrap();
                cmd.args(command_args(&buf, n)?);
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
    let mut phase = 0;
    loop {
        let r = device_ffi::at_human_launch(
            phase,
            sim.udid.as_bytes(),
            bundle.as_bytes(),
            publication.identifier.as_bytes(),
            url.as_bytes(),
            response.as_bytes(),
            &mut d,
        )
        .unwrap();
        phase = (r >> 32) as u32;
        if phase == 0 {
            return Ok(std::num::NonZeroU32::new(r as u32).map(|x| x.get()));
        }
        response = simulator::simctl(&command_args(&d, r as u32)?)?;
    }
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
        .map_err(|e| Failure::environment(simulator::message(15, &[&e.to_string()])))
}
