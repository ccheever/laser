        let mut pin = Some(pin_parent);
        let mut parent = None;
        let mut opened: Option<(Directory, bool)> = None;
        let mut step = 0;
        loop {
            step = crate::k::sec_store(
                step,
                exists,
                value.is_some(),
                parent_path.is_some(),
                opened.as_ref().is_some_and(|d| d.1),
            )
            .map_err(crate::store_error)?;
            match step {
                1 => flushing(&mut sync, |mut s| confirm_missing_store(&path, &mut s))?,
                2 => {
                    flushing(&mut sync, |mut s| prepare_parent(&path, &mut s))?;
                }
                3 => parent = parent_path.map(pin.take().unwrap()).transpose()?,
                4 => {
                    reopen_writable(parent.as_ref().unwrap())?;
                }
                5 => {
                    parent
                        .as_ref()
                        .unwrap()
                        .create_child(child.ok_or_else(missing_parent)?)?;
                }
                6 => flushing(&mut sync, |s| s(parent.as_ref().unwrap().file()))?,
                7 => {
                    opened = Some(Directory::open_private(
                        parent.as_ref(),
                        child.unwrap_or(path.as_os_str()),
                        value.is_none().then_some(name),
                    )?)
                }
                8 | 11 => {
                    let directory = &opened.as_ref().unwrap().0;
                    let mut confirm = || -> io::Result<()> {
                        if let Some((parent, parent_path)) = parent.as_ref().zip(parent_path) {
                            let identity = file_identity(directory.file())?;
                            let attachment = file_identity(parent.file())?;
                            directory.check_attachment(&path, identity, attachment)?;
                            confirm_ancestry(parent_path, parent, &mut sync)?;
                            directory.check_attachment(&path, identity, attachment)?;
                        }
                        Ok(())
                    };
                    if step == 11 {
                        confirm().map_err(durability_unknown)?
                    } else {
                        confirm()?
                    }
                }
                9 => {
                    let directory = &opened.as_ref().unwrap().0;
                    write_file(
                        directory,
                        name,
                        value,
                        || open_staging_file(directory, name),
                        |stage| directory.remove(stage),
                        File::sync_all,
                        |_| Ok(true),
                    )?;
                }
                10 => sync(opened.as_ref().unwrap().0.file()).map_err(durability_unknown)?,
                12 => return Ok(()),
                _ => return Err(missing_parent().into()),
            }
        }
