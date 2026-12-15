pub fn keep(design: &Path, exported: &str) -> std::io::Result<PathBuf> {
    use std::io::Write;
    let dir = baselines(design);
    plain_dir(dir.parent().expect("in .exact"))?;
    plain_dir(&dir)?;
    let digest = exact_forma::export::digest(exported).unwrap_or_default();
    let mut file = None;
    let mut phase = 0;
    let name = loop {
        let data = crate::fe::packet(std::process::id() as usize, phase, &[&digest]);
        let request = crate::fe::call(ffi::cli_fe_commit, &data);
        let (op, a, b) = crate::fe::pairs(&request).next().unwrap();
        match op {
            1 => {
                let _ = std::fs::remove_file(dir.join(a));
            }
            2 => {
                file = Some(
                    std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(dir.join(a))?,
                )
            }
            3 => file.as_mut().unwrap().write_all(a.as_bytes())?,
            4 => file.as_mut().unwrap().write_all(exported.as_bytes())?,
            5 => {
                drop(file.take());
                std::fs::rename(dir.join(a), dir.join(b))?;
            }
            6 => break a,
            7 => return Err(std::io::Error::other(a)),
            _ => unreachable!(),
        }
        phase += 1;
    };
    for (path, _) in baseline_files(&dir, Some(&name)) {
        let _ = std::fs::remove_file(path);
    }
    Ok(dir.join(name))
}
