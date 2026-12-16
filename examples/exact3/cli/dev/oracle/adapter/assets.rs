enum Resolved {
    Redirect {
        status: u16,
        location: String,
    },
    File {
        status: u16,
        content_type: u32,
        body: Vec<u8>,
    },
}

fn resolve_request(dir: &Path, routes: &[RouteRow], raw: &str) -> Resolved {
    let mut st = [0; 3];
    let mut d = vec![0; raw.len() + 96];
    let mut row: Option<&RouteRow> = None;
    let mut file = None;
    let mut location = None;
    let mut op = 0;
    let mut ok = true;
    loop {
        op = k::xcli_resolve(
            op,
            ok,
            row.is_some_and(|r| r.redirect.is_some()),
            row.is_some_and(|r| r.document.is_some()),
            row.and_then(|r| r.status).map_or(0, |s| u32::from(s) + 1),
            raw.as_bytes(),
            &mut d,
            &mut st,
        )
        .unwrap();
        let status = st[1] as u16;
        let text = std::str::from_utf8(&d[..st[2] as usize]).unwrap();
        match op {
            1 => {
                row = match_route(routes, text);
                ok = row.is_some();
            }
            2 => {
                let r = row.unwrap();
                location = r.location(raw, r.redirect.as_deref().unwrap());
                ok = location.is_some();
            }
            3..=6 => {
                let name = if op == 3 {
                    row.unwrap().document.as_deref().unwrap()
                } else {
                    text
                };
                file = read_confined_file(dir, name);
                ok = file.is_some();
            }
            7 => {
                return Resolved::File {
                    status,
                    content_type: 1,
                    body: text.as_bytes().to_vec(),
                }
            }
            8 => {
                let (path, body) = file.unwrap();
                return Resolved::File {
                    status,
                    content_type: content_type_for(&path),
                    body,
                };
            }
            9 => {
                return Resolved::Redirect {
                    status,
                    location: location.unwrap(),
                }
            }
            _ => unreachable!(),
        }
    }
}

fn read_confined_file(base: &Path, relative: &str) -> Option<(PathBuf, Vec<u8>)> {
    let mut st = [0; 6];
    let mut root = PathBuf::new();
    let mut path = PathBuf::new();
    let mut canon = PathBuf::new();
    let mut opened = None;
    let mut bytes = Vec::new();
    let mut op = 0;
    let (mut ok, mut special, mut size) = (true, false, 0);
    loop {
        op = k::xcli_asset(
            op,
            ok,
            special,
            size,
            relative.as_bytes(),
            root.as_os_str().as_encoded_bytes(),
            canon.as_os_str().as_encoded_bytes(),
            &mut st,
        )
        .unwrap();
        ok = true;
        special = false;
        size = 0;
        match op {
            0 => return None,
            1 => match fs::canonicalize(base) {
                Ok(p) => {
                    root = p;
                    path = root.clone();
                }
                Err(_) => ok = false,
            },
            2 => {
                path.push(&relative[st[1] as usize..st[3] as usize]);
                match fs::symlink_metadata(&path) {
                    Ok(m) => special = m.file_type().is_symlink(),
                    Err(_) => ok = false,
                }
            }
            3 => match fs::canonicalize(&path) {
                Ok(p) => canon = p,
                Err(_) => ok = false,
            },
            4 => {
                let mut opts = OpenOptions::new();
                opts.read(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    #[cfg(all(
                        target_os = "linux",
                        any(target_arch = "x86_64", target_arch = "x86")
                    ))]
                    opts.custom_flags(0o0400000);
                    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
                    opts.custom_flags(0o0100000);
                    #[cfg(target_os = "macos")]
                    opts.custom_flags(0x0100);
                }
                opened = opts.open(&path).ok();
                ok = opened.is_some();
            }
            5 => match opened.as_ref().unwrap().metadata() {
                Ok(m) => {
                    special = m.is_file();
                    size = m.len();
                }
                Err(_) => ok = false,
            },
            6 => {
                bytes = Vec::with_capacity(st[4] as usize);
                ok = opened
                    .take()
                    .unwrap()
                    .take(st[5].into())
                    .read_to_end(&mut bytes)
                    .is_ok();
                size = bytes.len() as u64;
            }
            7 => return Some((path, bytes)),
            _ => unreachable!(),
        }
    }
}
