fn lo_workspace_driver<T>(
    root: &Path,
    mut resolve: impl FnMut(&Path) -> std::io::Result<PathBuf>,
    mut load: impl FnMut(&[&str]) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("workspace_step") {
        return Ok(Vec::new());
    }
    let mut state = [0; 21];
    let mut bytes = Vec::new();
    let mut retained = Vec::new();
    let mut pending = [None, None];
    let mut reply = [0; 6];
    for turn in 0..=10 {
        let op = super::lo_port::ffi::lo_units_workspace_step(
            (turn != 0) as u32,
            1,
            root.as_os_str().as_bytes(),
            &mut state,
            &mut bytes,
            &reply,
        )
        .unwrap();
        let start = state[7] as usize;
        let arg = &bytes[start..start + state[8] as usize];
        let dest = state[9] as usize;
        reply = [state[1], 0, 0, state[2], state[3], 0];
        match op {
            0 => {
                return match state[11] {
                    0 => Ok(pending
                        .into_iter()
                        .enumerate()
                        .filter_map(|(i, slot)| (state[16] & (1 << i) != 0).then(|| slot.unwrap()))
                        .collect()),
                    1 if matches!(state[15], 2 | 3) => Err(String::from_utf8(
                        bytes[dest..dest + state[12] as usize].to_vec(),
                    )
                    .unwrap()),
                    _ => panic!("invalid K workspace result"),
                }
            }
            1 => {
                bytes.resize(state[6] as usize, 0);
                assert_eq!(retained.len(), state[10] as usize);
                bytes[dest..dest + retained.len()].copy_from_slice(&retained);
                reply[5] = retained.len() as u64;
                retained.clear();
            }
            37 => {
                match resolve(Path::new(OsStr::from_bytes(arg))) {
                    Ok(path) => retained.extend_from_slice(path.as_os_str().as_bytes()),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => reply[2] = 2,
                    Err(e) => {
                        reply[2] = 1;
                        retained = e.to_string().into_bytes();
                    }
                }
                reply[5] = retained.len() as u64;
            }
            20 => {
                let words: Vec<_> = std::str::from_utf8(arg).unwrap().split('\0').collect();
                match load(&words) {
                    Ok(value) => pending[state[2] as usize] = Some(value),
                    Err(msg) => {
                        reply[2] = 1;
                        retained = msg.into_bytes();
                        reply[5] = retained.len() as u64;
                    }
                }
            }
            _ => panic!("invalid K workspace request"),
        }
    }
    panic!("too many K workspace requests")
}

#[cfg(test)]
pub(super) fn lo_workspace_contract() {
    let out = lo_workspace_driver(
        Path::new("/x"),
        |p| Ok(p.to_path_buf()),
        |args| Ok(args[8].to_string()),
    );
    assert_eq!(out.unwrap(), ["game/Cargo.toml", "gpu/Cargo.toml"]);
}
