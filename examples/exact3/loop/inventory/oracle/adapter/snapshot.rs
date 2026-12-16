pub(crate) fn sync_snapshot(inputs: &Inputs, source: &Path) -> Result<(), String> {
    fn job(
        inputs: &Inputs,
        source: &Path,
        path: &Path,
        entry: Option<&Input>,
        phase: u64,
        kind: u64,
    ) -> Result<(), String> {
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
                    (20, 22) => walk(inputs, source, path)?,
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
    fn walk(inputs: &Inputs, source: &Path, path: &Path) -> Result<(), String> {
        for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let name = path
                .strip_prefix(source)
                .unwrap()
                .to_str()
                .ok_or("non UTF-8 input")?;
            let ty = entry.file_type().map_err(|e| e.to_string())?;
            let kind = if ty.is_dir() {
                1
            } else if ty.is_symlink() {
                2
            } else {
                0
            };
            job(inputs, source, &path, inputs.get(name), 1, kind)?;
        }
        Ok(())
    }
    job(inputs, source, source, None, 0, 0)?;
    walk(inputs, source, source)?;
    for (name, input) in inputs {
        job(inputs, source, &source.join(name), Some(input), 2, 0)?;
    }
    Ok(())
}
