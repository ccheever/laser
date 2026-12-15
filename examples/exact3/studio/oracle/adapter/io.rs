use super::*;

pub(super) fn text(reason: u32, fix: bool, name: &str, host: &str, detail: &str, n: u64) -> String {
    let capacity =
        ffi::studio_capacity(name.len() as u64, host.len() as u64, detail.len() as u64).unwrap();
    if capacity == 0 {
        return text(19, fix, "", "", "", 0);
    }
    let mut buf = vec![0; usize::try_from(capacity).unwrap()];
    let len = ffi::studio_text(
        reason,
        fix,
        name.as_bytes(),
        host.as_bytes(),
        detail.as_bytes(),
        n,
        &mut buf,
    )
    .unwrap();
    buf.truncate(len.try_into().unwrap());
    String::from_utf8(buf).unwrap()
}
pub(super) fn refuse(reason: u32, name: &str, host: &str, detail: &str, n: u64) -> Refused {
    if ffi::studio_capacity(name.len() as u64, host.len() as u64, detail.len() as u64).unwrap() == 0
    {
        return refuse(19, "", "", "", 0);
    }
    let code = match ffi::studio_code(reason).unwrap() {
        1 => Code::Unknown,
        2 => Code::Declared,
        3 => Code::NoHost,
        4 => Code::LiveBound,
        5 => Code::NotReproduced,
        6 => Code::Edit,
        _ => unreachable!(),
    };
    Refused::new(
        code,
        text(reason, false, name, host, detail, n),
        text(reason, true, name, host, detail, n),
    )
}

pub(super) fn revision(app: &Path) -> Result<String, String> {
    let mut manifest = vec![];
    let mut path = app.join("app.forma");
    let mut design = vec![];
    let mut source = vec![];
    let mut read_error = None;
    let mut pc = 0;
    let mut found = false;
    loop {
        pc = ffi::studio_io(pc, found, read_error.is_none()).unwrap();
        match pc {
            1 | 2 => {
                if pc == 1 {
                    manifest = std::fs::read(app.join("app.json")).unwrap_or_default();
                }
                let beside = pc == 2 && app.join("app.forma").is_file();
                if !fits(manifest.len()) {
                    return Err(text(19, false, "", "", "", 0));
                }
                let mut file = vec![0; manifest.len().max(9)];
                let n = ffi::studio_path(&manifest, beside, &mut file).unwrap();
                found = n >= 0;
                if found {
                    file.truncate(usize::try_from(n).unwrap());
                    path = app.join(String::from_utf8(file).unwrap());
                }
            }
            3 | 4 => {
                if pc == 4 {
                    path = app.join("app.contract");
                }
                match std::fs::read(&path) {
                    Ok(bytes) if !fits(bytes.len()) => return Err(text(19, false, "", "", "", 0)),
                    Ok(bytes) => {
                        if pc == 3 {
                            design = bytes
                        } else {
                            source = bytes
                        }
                    }
                    Err(e) => read_error = Some(e),
                }
            }
            5 => {
                let name = path.display().to_string();
                let why = read_error.unwrap().to_string();
                let capacity =
                    ffi::studio_capacity(name.len() as u64, why.len() as u64, 0).unwrap();
                if capacity == 0 {
                    return Err(text(19, false, "", "", "", 0));
                }
                let mut buf = vec![0; usize::try_from(capacity).unwrap()];
                let n = ffi::studio_io_error(name.as_bytes(), why.as_bytes(), &mut buf).unwrap();
                buf.truncate(n.try_into().unwrap());
                return Err(String::from_utf8(buf).unwrap());
            }
            0 => {
                let mut digest = [0; 16];
                assert!(ffi::studio_digest(&design, &source, &mut digest).unwrap());
                return Ok(String::from_utf8(digest.to_vec()).unwrap());
            }
            _ => unreachable!(),
        }
    }
}
