fn at_home_os(mut bytes: Vec<u8>, n: i64) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    if n == -1 { return None; }
    assert!(n >= 0 && n as usize <= bytes.len());
    bytes.truncate(n as usize);
    Some(std::ffi::OsString::from_vec(bytes).into())
}

fn at_home_bytes(p: &Path) -> &[u8] {
    p.as_os_str().as_encoded_bytes()
}

fn at_home_file(role: u32, base: &Path, name: &[u8]) -> Option<PathBuf> {
    let mut buf = vec![0; at_home_bytes(base).len() + name.len() + 40];
    let n = crate::at_bridge::at_freeze_path(role, at_home_bytes(base), name, &mut buf).unwrap();
    at_home_os(buf, n)
}

fn ancestor_cargo_dir(workspace: &Path, cargo_home: &Path) -> Option<PathBuf> {
    let workspace = fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_owned());
    let target = fs::canonicalize(cargo_home).unwrap_or_else(|_| cargo_home.to_owned());
    for i in 0.. {
        let raw = at_home_bytes(&workspace);
        let mut buf = vec![0; raw.len() + 8];
        let n = crate::at_bridge::at_home_candidate(raw, i, &mut buf).unwrap();
        let candidate = at_home_os(buf, n)?;
        let resolved = fs::canonicalize(&candidate).unwrap_or(candidate);
        if crate::at_bridge::at_home_matches(at_home_bytes(&target), at_home_bytes(&resolved)).unwrap() {
            return Some(target);
        }
    }
    unreachable!()
}

fn at_home_link_if_absent(parent: bool, work: &Path, name: &[u8], source: &Path, dest: &Path) {
    let link = |exists| crate::at_bridge::at_freeze_link(
        parent, name, at_home_bytes(source), at_home_bytes(work), exists,
    ).unwrap();
    if link(false) && link(dest.symlink_metadata().is_ok()) {
        let _ = std::os::unix::fs::symlink(source, dest);
    }
}

impl ReadFiles {
    pub(super) fn freeze_cargo_home(&self, work: &Path) -> Result<Option<PathBuf>> {
        use crate::at_bridge::{at_freeze_step, at_freeze_mode, at_freeze_error};
        use std::os::unix::fs::PermissionsExt;
        let source = self.cargo_home.as_deref();
        let ancestor = &self.ancestor_cargo_home;
        let configs = self.cargo_home_configs.borrow();
        let count = u32::try_from(configs.len()).map_err(|e| e.to_string())?;
        let mut slot = [0u32; 1];
        let mut entries = None;
        let mut root = PathBuf::new();
        let mut frozen = PathBuf::new();
        let mut file = PathBuf::new();
        let mut phase = 0;
        let mut result = 1;
        let mut detail = String::new();
        loop {
            let action = at_freeze_step(phase, result, count, source.is_some(), ancestor.is_some(), &mut slot).unwrap();
            phase = action;
            let request = match action {
                1 => return Ok(None),
                2 => return Ok(ancestor.clone()),
                3 => {
                    root = at_home_file(3, work, &[]).unwrap();
                    fs::create_dir_all(&root)
                }
                4 | 7 => {
                    let path = if action == 4 { at_home_file(4, source.unwrap(), &[]) }
                               else { source.map(Path::to_owned) };
                    entries = path.and_then(|p| fs::read_dir(p).ok());
                    result = u32::from(entries.is_some());
                    continue;
                }
                5 | 8 => {
                    result = match entries.as_mut().unwrap().next() {
                        None => { entries = None; 0 }
                        Some(Err(_)) => 2,
                        Some(Ok(entry)) => {
                            let parent = action == 5;
                            let base = if parent { &root } else { &frozen };
                            let name = entry.file_name();
                            let name = name.as_encoded_bytes();
                            let dest = at_home_file(action, base, name).unwrap();
                            at_home_link_if_absent(parent, work, name, &entry.path(), &dest);
                            1
                        }
                    };
                    continue;
                }
                6 => {
                    frozen = at_home_file(6, &root, &[]).unwrap();
                    fs::create_dir_all(&frozen)
                }
                9 => {
                    result = u32::from(source.unwrap().is_dir());
                    continue;
                }
                10 => {
                    let dest = at_home_file(10 + slot[0], &frozen, &[]).unwrap();
                    let src = at_home_file(10 + slot[0], source.unwrap(), &[]).unwrap();
                    at_home_link_if_absent(false, work, dest.file_name().unwrap().as_encoded_bytes(), &src, &dest);
                    Ok(())
                }
                11 => {
                    let (name, bytes) = &configs[slot[0] as usize];
                    file = at_home_file(13, &frozen, name.as_bytes()).unwrap();
                    fs::write(&file, bytes)
                }
                12 => fs::set_permissions(&file, fs::Permissions::from_mode(at_freeze_mode().unwrap())),
                13 => self.watch(&file),
                14 => return Ok(Some(frozen)),
                23 | 26 | 31 | 32 | 33 => {
                    let mut buf = vec![0; detail.len() + 128];
                    let n = at_freeze_error(action, detail.as_bytes(), &mut buf).unwrap();
                    assert!(n > 0 && n as usize <= buf.len());
                    buf.truncate(n as usize);
                    return Err(String::from_utf8(buf).unwrap().into());
                }
                _ => unreachable!("invalid home request"),
            };
            result = match request {
                Ok(()) => 1,
                Err(e) => { detail = e.to_string(); 0 }
            };
        }
    }
}
