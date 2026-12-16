fn xtc_scan(trust_fd: &File, kind: u32, active: u64) -> Result<(Vec<u64>, bool)> {
    let mut job = [0; 12];
    let mut versions = vec![0; if kind == 0 { 4096 } else { 0 }];
    let mut order = vec![
        0;
        match kind {
            0 => 4096,
            3 => 8192,
            _ => 0,
        }
    ];
    let mut text = [0; 64];
    let mut action = 0;
    let mut status = 0;
    let mut dir = None;
    let mut entry: Option<Vec<u8>> = None;
    let mut names = Vec::new();
    let mut failure = None;
    loop {
        let ticket = job[1];
        let op = crate::xtc::xtc_origin_scan(
            action,
            kind,
            active,
            ticket,
            status,
            entry.as_deref().unwrap_or_default(),
            &mut job,
            &mut versions,
            &mut order,
            &mut text,
        )
        .unwrap();
        if let Some(bytes) = entry.take() {
            if kind == 3 {
                names.push(bytes)
            }
        }
        if op == 0 {
            match job[2] {
                0 => {
                    let sorted = if kind == 0 {
                        order[..job[6] as usize]
                            .iter()
                            .map(|&i| versions[i as usize])
                            .collect()
                    } else {
                        Vec::new()
                    };
                    return Ok((sorted, job[10] != 0));
                }
                1 => return Err(failure.take().unwrap()),
                2 | 3 => {
                    return Err(refuse(
                        "toolchain.trust-refused",
                        std::str::from_utf8(&text[..job[11] as usize]).unwrap(),
                    ))
                }
                _ => panic!("invalid directory scan status"),
            }
        }
        action = 1;
        let observation = (|| -> Result<u32> {
            match op {
                1 => {
                    let fd = openat(
                        trust_fd,
                        ".",
                        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                        Mode::empty(),
                    )
                    .map_err(io)?;
                    dir = Some(Dir::read_from(File::from(fd)).map_err(io)?);
                }
                2 => match dir.as_mut().unwrap().next() {
                    None => return Ok(0),
                    Some(e) => entry = Some(e.map_err(io)?.file_name().to_bytes().to_vec()),
                },
                3 => drop(dir.take()),
                4 => {
                    let name = std::str::from_utf8(&names[job[10] as usize]).unwrap();
                    match unlinkat(trust_fd, name, AtFlags::empty()) {
                        Ok(()) => {}
                        Err(Errno::NOENT) => return Ok(3),
                        Err(e) => return Err(io(e)),
                    }
                }
                5 => trust_fd.sync_all().map_err(io)?,
                _ => panic!("invalid scan operation {op}"),
            }
            Ok(1)
        })();
        status = match observation {
            Ok(v) => v,
            Err(e) => {
                failure = Some(e);
                2
            }
        };
    }
}
