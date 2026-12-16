fn claim(path: &Path) -> io::Result<Option<UnixListener>> {
    let nanos = SystemTime::UNIX_EPOCH
        .elapsed()
        .map_or(0, |d| d.subsec_nanos());
    let mut name = [0; 21];
    let n = k::ses_launch_extension(std::process::id(), nanos, &mut name).unwrap();
    let own = path.with_extension(std::str::from_utf8(&name[..n as usize]).unwrap());
    let listener = UnixListener::bind(&own)?;
    let ino = || std::fs::symlink_metadata(path).map(|m| m.ino()).ok();
    let mut step = 1;
    let mut previous = None;
    let mut error = None;
    let result = loop {
        let (ok, exists, inode) = match step {
            1 => {
                error = std::fs::hard_link(&own, path).err();
                (
                    error.is_none(),
                    error
                        .as_ref()
                        .is_some_and(|e| e.kind() == io::ErrorKind::AlreadyExists),
                    0,
                )
            }
            2 | 4 => (UnixStream::connect(path).is_ok(), previous.is_some(), 0),
            3 => {
                previous = ino();
                (true, false, 0)
            }
            5 => {
                let now = ino();
                (now.is_some(), false, now.unwrap_or_default())
            }
            6 => (std::fs::remove_file(path).is_ok(), false, 0),
            7 => break Ok(Some(listener)),
            8 => break Ok(None),
            9 => break Err(error.unwrap()),
            _ => unreachable!(),
        };
        step = k::ses_launch_claim(step, ok, exists, previous.unwrap_or_default(), inode).unwrap();
    };
    let _ = std::fs::remove_file(&own);
    result
}
