fn diagnostic(tag: u32, file: &str, message: &str, display: &str) -> String {
    let mut dst = vec![];
    loop {
        let n = inventory::lo_inventory_format_error(
            tag,
            file.as_bytes(),
            message.as_bytes(),
            display.as_bytes(),
            &mut dst,
        )
        .unwrap() as usize;
        assert_ne!(n, 0);
        if n <= dst.len() {
            dst.truncate(n);
            return String::from_utf8(dst).unwrap();
        }
        dst.resize(n, 0);
    }
}

fn cache_job<T>(
    path: &Path,
    mode: u64,
    decode: impl FnOnce(&[u8]) -> Result<T, String>,
    serialize: impl FnOnce(&mut tempfile::NamedTempFile) -> Result<(), String>,
) -> Result<Option<T>, String> {
    use std::os::unix::ffi::OsStrExt;
    let mut decode = Some(decode);
    let mut result = None;
    let mut serialize = Some(serialize);
    let mut temp = None;
    let mut input = mode.to_le_bytes().to_vec();
    input.extend_from_slice(&(path.as_os_str().len() as u64).to_le_bytes());
    input.extend_from_slice(path.as_os_str().as_bytes());
    let mut b = Vec::new();
    let mut s = [0u64; 40];
    let mut r = [0u64; 6];
    let mut action = 0;
    loop {
        let op = inventory::lo_inventory_step(action, 6, &input, &mut s, &mut b, &r).unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        r = [s[1], 0, 0, s[2], s[3], 0];
        let arg = Path::new(std::ffi::OsStr::from_bytes(
            &b[s[7] as usize..(s[7] + s[8]) as usize],
        ));
        let result = match op {
            1 => {
                b.resize(s[6] as usize, 0);
                continue;
            }
            2 => tempfile::NamedTempFile::new_in(arg.parent().unwrap())
                .map(|file| {
                    temp = Some(file);
                    r[1] = 1;
                    vec![]
                })
                .map_err(|e| e.to_string()),
            3 => fs::read(arg).map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    r[2] = 2;
                }
                e.to_string()
            }),
            20 if s[4] == 67 => decode.take().unwrap()(&b[s[7] as usize..(s[7] + s[8]) as usize])
                .map(|v| {
                    result = Some(v);
                    vec![]
                }),
            20 => serialize.take().unwrap()(temp.as_mut().unwrap()).map(|_| vec![]),
            10 => temp
                .as_mut()
                .unwrap()
                .flush()
                .map(|_| vec![])
                .map_err(|e| e.to_string()),
            8 => temp
                .take()
                .unwrap()
                .persist(arg)
                .map(|_| vec![])
                .map_err(|e| {
                    let msg = e.to_string();
                    temp = Some(e.file);
                    msg
                }),
            5 => temp
                .take()
                .unwrap()
                .close()
                .map(|_| vec![])
                .map_err(|e| e.to_string()),
            _ => panic!("op {op}"),
        };
        let data = result.unwrap_or_else(|e| {
            if r[2] == 0 {
                r[2] = 1;
            }
            e.into_bytes()
        });
        let start = s[9] as usize;
        r[5] = u64::try_from(data.len()).unwrap();
        assert!(r[5] <= s[10]);
        b.resize(b.len().max(start + data.len()), 0);
        b[start..start + data.len()].copy_from_slice(&data);
    }
    assert!(temp.is_none());
    let output = &b[s[9] as usize..(s[9] + s[10]) as usize];
    if s[11] != 0 {
        let error = std::str::from_utf8(output).unwrap();
        if mode == 3 {
            return Err(diagnostic(s[25] as u32, &path.to_string_lossy(), "", error));
        }
        return Err(error.into());
    }
    Ok(result)
}
