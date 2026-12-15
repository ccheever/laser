fn collect(root: &Path, files: &mut Capture) -> Result<(), String> {
    let mut stack: Vec<fs::ReadDir> = Vec::new();
    let mut path = root.to_path_buf();
    let mut done = false;
    let mut directory = false;
    let mut step = 0;
    loop {
        let name = path.file_name().unwrap_or_default().as_bytes();
        step = k::se_directory(
            step,
            stack
                .len()
                .try_into()
                .map_err(|_| "directory depth exceeds storage limit")?,
            done,
            directory,
            name,
        )
        .map_err(|_| "directory entry exceeds storage limit")?;
        match step {
            0 => return Ok(()),
            1 => stack.push(fs::read_dir(&path).map_err(|e| format!("{}: {e}", path.display()))?),
            2 => match stack.last_mut().unwrap().next().transpose().map_err(io)? {
                None => done = true,
                Some(entry) => {
                    path = entry.path();
                    directory = path.is_dir();
                    done = false;
                }
            },
            3 => files.push(
                path.strip_prefix(root).unwrap_or(&path),
                &fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?,
            )?,
            4 => {
                stack.pop();
            }
            _ => unreachable!(),
        }
    }
}

// Also exercised by the installed revision-error probe.
#[doc(hidden)]
pub fn revision(root: &Path) -> Result<String, String> {
    let mut path = PathBuf::new();
    let mut design = Vec::new();
    let mut source = Vec::new();
    let mut failure = None;
    let mut found = false;
    let mut step = 0;
    loop {
        step = k::se_read(step, found, failure.is_none()).unwrap();
        match step {
            1 => {
                let bytes = fs::read(root.join("app.json")).unwrap_or_default();
                u32::try_from(bytes.len()).map_err(|_| "manifest exceeds storage limit")?;
                let mut name = vec![0; bytes.len()];
                let len = k::se_design(&bytes, &mut name).unwrap();
                found = len >= 0;
                if found {
                    name.truncate(len as usize);
                    path = root.join(String::from_utf8(name).unwrap());
                }
            }
            2 => {
                path = root.join("app.forma");
                found = path.is_file();
            }
            3 => match fs::read(&path) {
                Ok(data) => design = data,
                Err(e) => failure = Some(io(e)),
            },
            4 => {
                path = root.join("app.contract");
                match fs::read(&path) {
                    Ok(data) => source = data,
                    Err(e) => failure = Some(io(e)),
                }
            }
            5 => {
                let path = path.to_string_lossy();
                let error = failure.unwrap();
                let mut message = vec![0; path.len() + error.len() + 48];
                let len =
                    k::se_read_error(path.as_bytes(), error.as_bytes(), &mut message).unwrap();
                message.truncate(len.try_into().unwrap());
                return Err(String::from_utf8(message).unwrap());
            }
            0 => {
                let mut dst = [0; 16];
                if !k::se_digest(&design, &source, &mut dst)
                    .map_err(|_| "revision exceeds storage limit")?
                {
                    return Err("invalid revision digest".into());
                }
                return Ok(String::from_utf8(dst.to_vec()).unwrap());
            }
            _ => unreachable!(),
        }
    }
}
