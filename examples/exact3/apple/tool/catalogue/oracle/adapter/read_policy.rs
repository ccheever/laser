fn at_read_issue(issue: u32, detail: &str) -> String {
    let mut buf = vec![0; detail.len() + 128];
    let n = crate::at_bridge::at_catalogue_read_error(issue, detail.as_bytes(), &mut buf)
        .expect("K read failure");
    assert!(n > 0 && n as usize <= buf.len());
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}

fn at_normal_key(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    use crate::at_bridge::at_catalogue_key_path;
    let raw = path.as_os_str().as_bytes();
    let mut buf = vec![0; raw.len()];
    let n = at_catalogue_key_path(1, raw, &[], &mut buf).unwrap();
    let canonical = match n {
        -1 => None,
        n => fs::canonicalize(Path::new(std::ffi::OsStr::from_bytes(&buf[..n as usize]))).ok(),
    };
    let (phase, parent) = match &canonical {
        Some(p) => (2, p.as_os_str().as_bytes()),
        None => (3, &[][..]),
    };
    buf.resize(parent.len() + raw.len() + 1, 0);
    let n = at_catalogue_key_path(phase, raw, parent, &mut buf).unwrap();
    assert!(n >= 0 && n as usize <= buf.len());
    buf.truncate(n as usize);
    buf
}

impl ReadFiles {
    pub(super) fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        let home = self.cargo_home.as_deref();
        let action = crate::at_bridge::at_catalogue_read_action(
            path.as_os_str().as_encoded_bytes(),
            home.map_or(&[][..], |p| p.as_os_str().as_encoded_bytes()),
            home.is_some(),
            self.ancestor_cargo_home.is_some(),
        ).expect("K read action");
        let mut phase = 0;
        let mut failure = None;
        let mut bytes = None;
        loop {
            phase = crate::at_bridge::at_catalogue_read_step(phase, action, failure.is_none()).unwrap();
            failure = match phase {
                1 => self.watch(path).err(),
                2 => fs::read(path).map(|data| bytes = Some(data)).err(),
                3 => self.watch_config_chain(path).err(),
                4 => {
                    let name = path.file_name().unwrap().to_str().unwrap();
                    self.cargo_home_configs.borrow_mut().push((name.to_owned(), bytes.as_ref().unwrap().clone()));
                    None
                }
                5 => return Ok(bytes.unwrap()),
                6 => return Err(failure.unwrap()),
                _ => unreachable!("invalid file read request"),
            };
        }
    }

    pub(super) fn configured(&self, loaded: &[PathBuf]) -> Result<()> {
        let snapshot = self.snapshot.borrow();
        let mut data = Vec::new();
        let mut cuts = vec![0];
        let mut present = snapshot.present().into_iter();
        let mut cursor = [0];
        let count = loaded.len().try_into().map_err(|e: std::num::TryFromIntError| e.to_string())?;
        let mut phase = 0;
        let mut observed = 0;
        loop {
            phase = crate::at_bridge::at_catalogue_key_step(phase, observed, count, &mut cursor).unwrap();
            observed = match phase {
                1 => match present.next() {
                    None => 0,
                    Some(file) => {
                        data.extend(at_normal_key(file));
                        cuts.push(u32::try_from(data.len()).map_err(|e| e.to_string())?);
                        1
                    }
                },
                2 => {
                    let query = at_normal_key(&loaded[cursor[0] as usize]);
                    let step = crate::at_bridge::at_catalogue_key_lookup(&data, &cuts, &query).unwrap();
                    step
                }
                3 => return Ok(()),
                4 => return Err(at_read_issue(8, &loaded[cursor[0] as usize].display().to_string()).into()),
                _ => unreachable!("invalid path table request"),
            };
        }
    }

    pub(super) fn unchanged(&self) -> Result<()> {
        use crate::at_bridge::at_catalogue_unchanged;
        let mut step = at_catalogue_unchanged(0, 1).unwrap();
        let mut detail = String::new();
        loop {
            step = match step {
                1 => match self.dirs.borrow_mut().first_changed() {
                    Ok(None) => at_catalogue_unchanged(1, 1),
                    Ok(Some(p)) => {
                        detail = p.display().to_string();
                        at_catalogue_unchanged(1, 2)
                    }
                    Err(err) => {
                        detail = err.to_string();
                        at_catalogue_unchanged(1, 0)
                    }
                },
                2 => match self.snapshot.borrow().first_changed() {
                    Ok(None) => at_catalogue_unchanged(2, 1),
                    Ok(Some(p)) => {
                        detail = p.display().to_string();
                        at_catalogue_unchanged(2, 2)
                    }
                    Err(err) => {
                        assert_eq!(at_catalogue_unchanged(2, 0).unwrap(), 5);
                        return Err(err);
                    }
                },
                4 | 6 => return Err(at_read_issue(step, &detail).into()),
                7 => return Ok(()),
                _ => unreachable!("invalid watched input step"),
            }.expect("K verification request");
        }
    }
}
