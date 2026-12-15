    let opened = rustix::fs::openat(dir_fd, name, flags, Mode::empty()).map(File::from);
    let regular = match &opened {
        Ok(file) => file.metadata().map_err(io_err)?.is_file(),
        Err(_) => false,
    };
    let error = opened.as_ref().err().copied();
    let status = k::sec_open_read(
        error == Some(rustix::io::Errno::NOENT),
        error == Some(rustix::io::Errno::LOOP),
        error.is_some(),
        regular,
    )
    .map_err(trap)?;
    match status {
        0 => opened.map(Some).map_err(trap),
        1 => Ok(None),
        2 => Err(SecretStoreError::SymlinkRefused { path: dir.join(name) }),
        3 => Err(io_err(std::io::Error::from(error.unwrap()))),
        4 => Err(SecretStoreError::Io {
            message: format!("{} is not a regular file", dir.join(name).display()),
        }),
        _ => Err(trap(status)),
    }
