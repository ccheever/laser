    let mut stage: Option<File> = None;
    let mut matched = false;
    let mut step = 0;
    loop {
        step = crate::k::sec_attachment(step, marker.is_some(), matched, cfg!(unix))
            .map_err(|e| io::Error::other(format!("{e:?}")))?;
        match step {
            1 => directory.remove(LEASE_STAGE)?,
            2 => {
                let opened = marker.as_mut().unwrap();
                opened.rewind()?;
                let mut previous = Vec::new();
                opened
                    .take(expected.len() as u64 + 1)
                    .read_to_end(&mut previous)?;
                matched = previous == expected;
            }
            3 => stage = Some(directory.open_credential_stage(LEASE_STAGE)?),
            4 => stage.as_mut().unwrap().write_all(expected)?,
            5 => sync(stage.as_ref().unwrap())?,
            6 => directory.check_credential_stage(LEASE_STAGE, stage.as_ref().unwrap())?,
            7 => directory.check_credential_stage(LEASE_FILE, marker.as_ref().unwrap())?,
            8 => {
                drop(marker.take());
                directory.install(LEASE_STAGE, LEASE_FILE)?;
            }
            9 => return Ok(marker.unwrap()),
            10 => return Ok(stage.unwrap()),
            _ => unreachable!(),
        }
    }
