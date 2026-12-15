fn lo_covered(
    word: &str,
    mut resolve: impl FnMut(Option<&Path>) -> Option<PathBuf>,
    mut read: impl FnMut(&str) -> bool,
) -> Option<PathBuf> {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    #[cfg(test)]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("covered") {
        return None;
    }
    let mut state = [0; 18];
    let mut reply = [0; 6];
    let mut bytes = Vec::new();
    let mut cached = None;
    let mut action = 0;
    for _ in 0..7 {
        let op = super::lo_port::ffi::lo_units_covered_step(
            action,
            2,
            word.as_bytes(),
            &mut state,
            &mut bytes,
            &reply,
        )
        .unwrap();
        action = 1;
        reply = [state[1], 0, 0, state[2], state[3], 0];
        let start = state[7] as usize;
        let output = state[9] as usize;
        let input = &bytes[start..start + state[8] as usize];
        match op {
            0 => {
                return (state[11] == 0).then(|| {
                    PathBuf::from(OsStr::from_bytes(
                        &bytes[output..output + state[12] as usize],
                    ))
                })
            }
            37 => {
                let path = match state[4] {
                    1 => None,
                    3 => Some(Path::new(OsStr::from_bytes(input))),
                    _ => unreachable!(),
                };
                cached = resolve(path);
                if let Some(p) = &cached {
                    reply[5] = p.as_os_str().as_bytes().len() as u64;
                } else {
                    reply[2] = 1;
                }
            }
            1 => {
                let result = cached.take().unwrap();
                let data = result.as_os_str().as_bytes();
                bytes.resize(state[6] as usize, 0);
                bytes[output..output + state[10] as usize].copy_from_slice(data);
                reply[5] = data.len() as u64;
            }
            20 => reply[1] = read(std::str::from_utf8(input).unwrap()) as u64,
            _ => panic!("invalid K path request"),
        }
    }
    panic!("too many K path requests")
}

#[cfg(test)]
pub(super) fn lo_covered_contract() {
    let mut visit = Vec::new();
    let resolved = lo_covered(
        "a/./b",
        |arg| {
            if let Some(p) = arg {
                assert_eq!(p.as_os_str(), "/r/a/./b");
                Some("/r/z".into())
            } else {
                Some("/r".into())
            }
        },
        |name| {
            visit.push(name.to_string());
            true
        },
    );
    assert_eq!(resolved, Some("/r/z".into()));
    assert_eq!(visit, ["a/b", "z"]);
}
