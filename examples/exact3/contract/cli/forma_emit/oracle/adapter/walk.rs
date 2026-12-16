fn read_source(path: &Path) -> std::io::Result<Vec<(String, String)>> {
    // Only the requested OS handles and initialized storage live across calls.
    let mut detached = Vec::new();
    let mut paths = vec![path.to_path_buf()];
    let mut entries = None;
    let mut state = vec![0; 8];
    let mut dirs = vec![0; 8];
    let mut data = vec![0; 256];
    let mut event = (
        if path.is_dir() { 5 } else { 4 },
        0u32,
        Vec::new(),
        String::new(),
    );
    loop {
        let (kind, id, name, text) = &event;
        let op = crate::fe::ffi::cli_fe_walk(
            *kind,
            *id,
            name,
            text.as_bytes(),
            &mut state,
            &mut dirs,
            &mut data,
        )
        .unwrap();
        match op {
            -1 => data.resize(crate::fe::grow(data.len()), 0),
            -4 => state.resize(crate::fe::grow(state.len()), 0),
            -5 => dirs.resize(crate::fe::grow(dirs.len()), 0),
            0 => {
                if !detached.is_empty() {
                    // K recorded the normalized names and the inline text ends.
                    // Restore only fields stored outside the bounded packet.
                    let count = state[4] as usize;
                    let base = 12 + 8 * count;
                    let mut start = base;
                    let mut rows = Vec::with_capacity(count);
                    for i in 0..count {
                        let middle = base + state[6 + 2 * i] as usize;
                        let end = base + state[7 + 2 * i] as usize;
                        let name = String::from_utf8(data[start..middle].to_vec()).unwrap();
                        let text =
                            detached
                                .get_mut(i)
                                .and_then(Option::take)
                                .unwrap_or_else(|| {
                                    String::from_utf8(data[middle..end].to_vec()).unwrap()
                                });
                        rows.push((name, text));
                        start = end;
                    }
                    return Ok(crate::fe::ordered_sources(rows));
                }
                let result =
                    crate::fe::call(crate::fe::ffi::cli_fe_sources, &data[..state[5] as usize]);
                return Ok(crate::fe::pairs(&result).map(|(_, a, b)| (a, b)).collect());
            }
            1 | 4 => {
                if op == 1 {
                    entries = Some(std::fs::read_dir(&paths[state[1] as usize])?);
                }
                event = match entries.as_mut().unwrap().next().transpose()? {
                    Some(entry) => {
                        let p = entry.path();
                        let ty = entry.file_type()?;
                        let kind = if ty.is_dir() {
                            1
                        } else if ty.is_file() {
                            2
                        } else if ty.is_symlink()
                            && std::fs::metadata(&p).is_ok_and(|m| m.is_file())
                        {
                            3
                        } else {
                            0
                        };
                        let id = u32::try_from(paths.len()).unwrap();
                        paths.push(p);
                        (
                            kind,
                            id,
                            entry.file_name().as_encoded_bytes().to_vec(),
                            String::new(),
                        )
                    }
                    None => (0, u32::MAX, Vec::new(), String::new()),
                };
            }
            2 => {
                let p = &paths[state[1] as usize];
                let name = p
                    .strip_prefix(path)
                    .ok()
                    .filter(|s| !s.as_os_str().is_empty())
                    .unwrap_or(p);
                let mut text = std::fs::read_to_string(p)?;
                if text.len() > crate::fe::PART {
                    crate::fe::lend(&text)?;
                    detached.resize_with(state[4] as usize, || None);
                    detached.push(Some(std::mem::take(&mut text)));
                }
                event = (
                    6,
                    state[1],
                    name.to_string_lossy().as_bytes().to_vec(),
                    text,
                );
            }
            3 => {
                return Err(std::io::Error::other(
                    String::from_utf8(data[..state[5] as usize].to_vec()).unwrap(),
                ))
            }
            code => {
                return Err(std::io::Error::other(format!(
                    "source walk failed ({code})"
                )))
            }
        }
    }
}
