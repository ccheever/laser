impl Launched {
    fn operations(&self) -> u32 {
        let tag = match self {
            Self::Plain(_) => 0,
            Self::InPlace(_) => 1,
            Self::Candidate(_) => 2,
            Self::Staged(_) => 3,
            Self::Scoped(_) => 4,
            Self::StagedAt(_) => 5,
        };
        crate::k::host_carrier(tag).unwrap()
    }
}
pub fn revision(app: &Path) -> Result<String, String> {
    let mut request = crate::k::host_revision_request(0, false, true).unwrap();
    let mut selected = None;
    let mut design = vec![];
    let mut entry = vec![];
    let mut error = None;
    loop {
        match request {
            0 => return Ok(revision_of(&design, &entry)),
            1 => {
                let json = std::fs::read(app.join("app.json")).unwrap_or_default();
                let mut name = vec![0; (json.len() + 16).min(u32::MAX as usize)];
                let n = crate::k::host_design(&json, false, &mut name).unwrap();
                if n >= 0 {
                    selected = Some(app.join(std::str::from_utf8(&name[..n as usize]).unwrap()));
                }
            }
            2 => {
                let mut buf = [0; 16];
                let n = crate::k::host_design(&[], true, &mut buf).unwrap();
                let path = app.join(std::str::from_utf8(&buf[..n as usize]).unwrap());
                if path.is_file() {
                    selected = Some(path)
                }
            }
            3 | 4 => {
                let path = if request == 3 {
                    selected.take().unwrap()
                } else {
                    app.join("app.contract")
                };
                match std::fs::read(&path) {
                    Ok(bytes) => {
                        if request == 3 {
                            design = bytes
                        } else {
                            entry = bytes
                        }
                    }
                    Err(e) => error = Some((path, e)),
                }
            }
            5 => {
                let (path, e) = error.unwrap();
                let name = path.display().to_string();
                let message = e.to_string();
                let mut buf = vec![0; (name.len() + message.len() + 48).min(u32::MAX as usize)];
                let n = crate::k::host_read_failure(name.as_bytes(), message.as_bytes(), &mut buf)
                    .unwrap();
                buf.truncate(n as usize);
                return Err(String::from_utf8(buf).unwrap());
            }
            _ => unreachable!(),
        }
        request =
            crate::k::host_revision_request(request, selected.is_some(), error.is_none()).unwrap();
    }
}
