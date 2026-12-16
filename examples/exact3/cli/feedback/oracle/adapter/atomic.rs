pub fn with_file_lock<T>(
    lock_path: &Path,
    f: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let mut state = [0; 3];
    let mut lock = None;
    let mut callback = Some(f);
    let mut value = None;
    let mut error = String::new();
    let mut op = k::xcli_file_step(0, false, false, &mut state).unwrap();
    loop {
        let result = match op {
            1 => lock_path
                .parent()
                .map_or(Ok(()), fs::create_dir_all)
                .map_err(|e| e.to_string()),
            2 => OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(lock_path)
                .map(|v| lock = Some(v))
                .map_err(|e| e.to_string()),
            3 => lock.as_ref().unwrap().lock().map_err(|e| e.to_string()),
            4 => callback.take().unwrap()().map(|v| value = Some(v)),
            5 => {
                let _ = lock.as_ref().unwrap().unlock();
                Ok(())
            }
            12 => return Ok(value.unwrap()),
            13 => return Err(error),
            _ => panic!("invalid lock request"),
        };
        let ok = result.is_ok();
        if let Err(e) = result {
            error = e
        }
        op = k::xcli_file_step(op, false, ok, &mut state).unwrap()
    }
}
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let mut tmp = PathBuf::new();
    let mut state = [0; 3];
    let mut file = None;
    let mut error = String::new();
    let mut op = k::xcli_file_step(0, true, false, &mut state).unwrap();
    loop {
        let result = match op {
            1 => fs::create_dir_all(parent),
            6 => {
                let s = path.file_name().and_then(|x| x.to_str());
                let nonce = mint_uuid_v4();
                let mut buf = vec![0; s.unwrap_or_default().len() + nonce.len() + 10];
                let n = k::xcli_temp_name(
                    s.is_some(),
                    s.unwrap_or_default().as_bytes(),
                    nonce.as_bytes(),
                    &mut buf,
                )
                .unwrap();
                tmp = parent.join(std::str::from_utf8(&buf[..n as usize]).unwrap());
                File::create(&tmp).map(|v| file = Some(v))
            }
            7 => file.as_mut().unwrap().write_all(bytes),
            8 => file.as_ref().unwrap().sync_all(),
            9 => {
                drop(file.take());
                Ok(())
            }
            10 => fs::rename(&tmp, path),
            11 => {
                let _ = fs::remove_file(&tmp);
                Ok(())
            }
            12 => return Ok(()),
            13 => return Err(error),
            _ => panic!("invalid atomic file request"),
        };
        let ok = result.is_ok();
        if let Err(e) = result {
            error = e.to_string()
        }
        op = k::xcli_file_step(op, true, ok, &mut state).unwrap();
    }
}
