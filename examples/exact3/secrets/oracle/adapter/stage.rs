    let mut open = Some(open_stage);
    let mut discard = Some(discard_stage);
    let mut ask = Some(permit);
    let mut staged: Option<(S, File)> = None;
    let mut prior = None;
    let mut last = None;
    let mut step = 0;
    let mut completion = 0;
    loop {
        step =
            crate::k::sec_stage(step, completion, value.is_some()).map_err(crate::store_error)?;
        completion = 0;
        let result = match step {
            1 => open.take().unwrap()().map(|pair| staged = Some(pair)),
            2 => staged
                .as_mut()
                .unwrap()
                .1
                .write_all(value.unwrap().as_bytes()),
            3 => sync(&staged.as_ref().unwrap().1),
            4 => {
                ask.take().unwrap()(staged.as_ref().map(|(name, f)| (name.as_ref(), f))).map(|ok| {
                    if !ok {
                        completion = 2
                    }
                })
            }
            5 => directory.install(staged.as_ref().unwrap().0.as_ref(), name),
            6 => directory.remove(name),
            7 => directory.file().sync_all(),
            8 | 9 => {
                prior = last.take();
                discard.take().unwrap()(staged.as_ref().unwrap().0.as_ref())
            }
            10 | 11 => sync(directory.file()),
            12 => return Ok(false),
            13 => return Ok(true),
            14 => return Err(SecretError::from(prior.unwrap())),
            15 => return Err(SecretError::from(last.unwrap())),
            16 => return Err(durability_unknown(last.unwrap())),
            _ => unreachable!(),
        };
        if let Err(e) = result {
            last = Some(e);
            completion = 1;
        }
    }
