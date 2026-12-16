fn publish(directory: &Path, bytes: &[u8]) -> Result<PathBuf, String> {
    let mut temp = None;
    let mut state = [0; 18];
    let mut digest = [0; 64];
    let mut reply = [0; 6];
    let mut action = 0;
    let mut error = None;
    loop {
        let op = k::lo_checks_step(action, 5, bytes, &mut state, &mut digest, &reply).unwrap();
        let path = directory.join(format!("pack-{}.json", std::str::from_utf8(&digest).unwrap()));
        reply = [state[1], 0, 0, state[2], state[3], 0];
        let result = match op {
            0 => {
                if let Some(e) = error { return Err(e); }
                assert_eq!((state[11], state[12]), (0, 64));
                return Ok(path);
            }
            18 => fs::create_dir_all(directory).map_err(|e| e.to_string()),
            2 => tempfile::NamedTempFile::new_in(directory)
                .map(|f| temp=Some(f)).map_err(|e| e.to_string()),
            4 => {
                let start=state[7] as usize;
                temp.as_mut().unwrap().write_all(&bytes[start..start+state[8] as usize])
                    .map(|_| reply[5]=state[8]).map_err(|e| e.to_string())
            }
            8 => temp.take().unwrap().persist(path).map(|_| ()).map_err(|e| {
                let reason=e.to_string();
                temp=Some(e.file);
                reason
            }),
            5 => temp.take().unwrap().close().map_err(|e| e.to_string()),
            _ => unreachable!(),
        };
        if let Err(e) = result {
            error.get_or_insert(e);
            reply[2]=1;
        }
        action=1;
    }
}
