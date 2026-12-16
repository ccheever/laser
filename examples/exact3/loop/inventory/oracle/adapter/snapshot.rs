pub(crate) fn sync_snapshot(inputs: &Inputs, source: &Path) -> Result<(), String> {
    fn job(path: &Path, entry: Option<&Input>, phase: u64, kind: u64) -> Result<(), String> {
        use std::os::unix::{ffi::OsStrExt, fs::PermissionsExt};
        let wanted = entry.map_or(0, |x| if x.link.is_some() { 2 } else { 1 });
        let flags = [
            phase,
            kind,
            wanted,
            entry.is_some_and(|x| x.executable) as u64,
        ];
        let input: Vec<_> = flags.into_iter().flat_map(u64::to_le_bytes).collect();
        let mut s = [0; 40];
        let mut r = [0; 6];
        let mut b = Vec::new();
        let mut action = 0;
        loop {
            let op =
                crate::inventory::lo_inventory_step(action, 2, &input, &mut s, &mut b, &r).unwrap();
            if op == 0 {
                break;
            }
            action = 1;
            r = [s[1], 0, 0, s[2], s[3], 0];
            let arg = &b[s[7] as usize..(s[7] + s[8]) as usize];
            let effect = || -> Result<Vec<u8>, String> {
                let io = |e: std::io::Error| e.to_string();
                match (op, s[4]) {
                    (18, 20) => fs::create_dir_all(path).map_err(io)?,
                    (18, 27) => fs::create_dir_all(path.parent().unwrap()).map_err(io)?,
                    (9, 21) => fs::remove_dir_all(path).map_err(io)?,
                    (9, 24) => fs::remove_file(path).map_err(io)?,
                    (9, 32) => fs::remove_dir(path).map_err(io)?,
                    (7, 31) => r[1] = fs::read_dir(path).map_err(io)?.next().is_some() as u64,
                    (3, _) => return fs::read(path).map_err(io),
                    (19, _) => {
                        return Ok(fs::read_link(path)
                            .map_err(io)?
                            .as_os_str()
                            .as_bytes()
                            .to_vec())
                    }
                    (6, _) => {
                        fs::symlink_metadata(path).map_err(io)?;
                    }
                    (4, _) => fs::write(path, arg).map_err(io)?,
                    (33, _) => std::os::unix::fs::symlink(std::ffi::OsStr::from_bytes(arg), path)
                        .map_err(io)?,
                    (34, _) => fs::set_permissions(path, fs::Permissions::from_mode(s[5] as u32))
                        .map_err(io)?,
                    (20, _) => {
                        let input = entry.unwrap();
                        return match &input.link {
                            Some((target, _)) => Ok(target.as_os_str().as_bytes().to_vec()),
                            None => input.bytes().map(<[u8]>::to_vec),
                        };
                    }
                    _ => panic!("op {op}"),
                }
                Ok(vec![])
            };
            let mut effect = effect;
            let data = effect().unwrap_or_else(|e| {
                r[2] = 1;
                e.into_bytes()
            });
            let start = s[9] as usize;
            r[5] = u64::try_from(data.len()).unwrap();
            assert!(r[5] <= s[10]);
            b.resize(b.len().max(start + data.len()), 0);
            b[start..start + data.len()].copy_from_slice(&data);
        }
        if s[11] != 0 {
            return Err(String::from_utf8_lossy(&b[s[9] as usize..(s[9] + s[10]) as usize]).into());
        }
        Ok(())
    }
    use std::os::unix::ffi::OsStrExt;
    let mut s = [0u64; 40];
    let mut r = [0u64; 6];
    let mut b = vec![];
    let mut action = 0;
    let mut path = source.to_owned();
    let mut handles: Vec<Option<(PathBuf, fs::ReadDir)>> = vec![];
    loop {
        let op = crate::inventory::lo_inventory_directories(
            action,
            &inputs.index,
            &inputs.text,
            &mut s,
            &b,
            &r,
        )
        .unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        r = [s[1], 0, 0, s[2], s[3], 0];
        let io = |e: std::io::Error| e.to_string();
        let mut effect = || -> Result<Vec<u8>, String> {
            match (op, s[4]) {
                (18, _) => fs::create_dir_all(&path).map_err(io)?,
                (2, _) => {
                    if handles.len() <= s[2] as usize {
                        handles.resize_with(s[2] as usize + 1, || None);
                    }
                    handles[s[2] as usize] = Some((path.clone(), fs::read_dir(&path).map_err(io)?));
                }
                (5, _) => {
                    path = handles[s[2] as usize].take().unwrap().0;
                }
                (7, 72) => {
                    if let Some(entry) = handles[s[2] as usize].as_mut().unwrap().1.next() {
                        let entry = entry.map_err(io)?;
                        path = entry.path();
                        let ty = entry.file_type().map_err(io)?;
                        r[1] = if ty.is_dir() {
                            2
                        } else if ty.is_symlink() {
                            3
                        } else {
                            1
                        };
                        return Ok(path
                            .strip_prefix(source)
                            .unwrap()
                            .as_os_str()
                            .as_bytes()
                            .to_vec());
                    }
                }
                (7, 75) => r[1] = fs::read_dir(&path).map_err(io)?.next().is_some() as u64,
                (9, _) => fs::remove_dir(&path).map_err(io)?,
                (20, 73) => job(
                    &path,
                    inputs.values.get(s[26] as usize).map(|p| &p.1),
                    1,
                    s[27],
                )?,
                (20, 78) => {
                    let (name, entry) = &inputs.values[s[26] as usize];
                    job(&source.join(name), Some(entry), 2, 0)?;
                }
                _ => panic!("op {op}"),
            }
            Ok(vec![])
        };
        let data = effect().unwrap_or_else(|e| {
            r[2] = 1;
            e.into_bytes()
        });
        r[5] = u64::try_from(data.len()).unwrap();
        if !data.is_empty() {
            b = data;
        }
    }
    assert!(handles.iter().all(Option::is_none));
    if s[15] == 16 {
        return Err("non UTF-8 input".into());
    }
    if s[11] != 0 {
        return Err(String::from_utf8_lossy(&b[..s[10] as usize]).into());
    }
    Ok(())
}
