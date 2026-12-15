fn remembered_path(app: &Path, kind: u32) -> std::path::PathBuf {
    let mut buf = [0; 64];
    let n = device_ffi::at_remembered_path(kind, std::process::id(), &mut buf).unwrap();
    app.join(std::str::from_utf8(&buf[..n as usize]).unwrap())
}

pub fn read_remembered(app: &Path) -> Option<String> {
    let bytes = fs::read(remembered_path(app, 2)).ok()?;
    let mut d = vec![0; bytes.len()];
    let n = device_ffi::at_read_remembered(&bytes, &mut d).unwrap();
    if n == 0 {
        return None;
    }
    d.truncate(n as usize);
    Some(String::from_utf8(d).unwrap())
}

pub fn write_remembered(app: &Path, udid: &str) -> Result<()> {
    let paths = [0, 1, 2].map(|kind| remembered_path(app, kind));
    let mut d = vec![0; udid.len() + 1];
    let n = device_ffi::at_write_remembered(udid.as_bytes(), &mut d).unwrap();
    let mut job = [0; 17];
    job[0] = 1;
    let mut done = Vec::new();
    let mut result = Ok(());
    loop {
        assert_eq!(device_ffi::at_remembered_step(&mut job, &done).unwrap(), 0);
        if job[8] != 0 {
            return result;
        }
        let path = &paths[job[13] as usize];
        let (label, reply) = match job[16] {
            1 => (16, fs::create_dir_all(path)),
            2 => (13, fs::write(path, &d[..n as usize])),
            3 => (17, fs::rename(&paths[1], path)),
            _ => unreachable!(),
        };
        result = reply.map_err(|e| {
            simulator::message(label, &[&path.display().to_string(), &e.to_string()]).into()
        });
        done = job[9..13].to_vec();
        done.resize(8, 0);
        done[5] = result.is_err().into();
    }
}
