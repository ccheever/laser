fn at_resident_text(issue: u32, value: &str) -> String {
    let mut buf = vec![0; value.len() + 128];
    let n = crate::at_bridge::at_catalogue_resident_text(issue, value.as_bytes(), &mut buf)
        .expect("K resident message");
    assert!(n > 0 && n as usize <= buf.len());
    buf.truncate(n as usize);
    String::from_utf8(buf).expect("K resident UTF-8")
}

fn at_resident_path(role: u32, base: &Path, value: &[u8]) -> Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    let raw = base.as_os_str().as_encoded_bytes();
    let mut buf = vec![0; raw.len() + value.len() + 64];
    let n = crate::at_bridge::at_catalogue_resident_path(role, raw, value, &mut buf)
        .expect("K resident path");
    if n == -1 { return Err(at_resident_text(32, "").into()); }
    assert!(n > 0 && n as usize <= buf.len());
    buf.truncate(n as usize);
    Ok(std::ffi::OsString::from_vec(buf).into())
}

fn at_resident_next(phase: u32, observation: u32) -> u32 {
    crate::at_bridge::at_catalogue_resident(phase, observation).expect("K resident operation")
}

impl ResidentInputs {
    fn hold(directory: &Path, key: &str, waiting: impl FnOnce(), mut action: u32) -> Result<Self> {
        let mut open = None;
        let mut waiting = Some(waiting);
        let mut error = String::new();
        loop {
            let result = match action {
                1 => fs::OpenOptions::new().create(true).truncate(false).write(true)
                    .open(at_resident_path(1, directory, key.as_bytes())?)
                    .map(|fd| open = Some(fd)),
                2 => match open.as_ref().unwrap().try_lock() {
                    Ok(()) => Ok(()),
                    Err(fs::TryLockError::WouldBlock) => {
                        action = at_resident_next(action, 2);
                        continue;
                    }
                    Err(fs::TryLockError::Error(e)) => Err(e),
                },
                3 => { waiting.take().unwrap()(); Ok(()) }
                4 => open.as_ref().unwrap().lock(),
                5 => return Ok(Self {
                    at_slots: crate::at_bridge::at_resident_hold(
                        &mut crate::at_bridge::AtStoreLock { path: 0, file: 0, held: 1 }, 0, 0,
                    ).expect("K resident transfer"),
                    directory: at_resident_path(2, directory, key.as_bytes())?,
                    configuration: Vec::new(),
                    _lock: open.expect("K resident lock"),
                }),
                21 => return Err(at_resident_text(action, &error).into()),
                _ => panic!("invalid K lock request {action}"),
            };
            let observed = match result {
                Ok(()) => 1,
                Err(e) => { error = e.to_string(); 0 }
            };
            action = at_resident_next(action, observed);
        }
    }

    pub(super) fn marker(&self) -> PathBuf {
        at_resident_path(3, &self.directory, &[]).expect("K verified marker")
    }

    pub(super) fn verify(mut self) -> Result<()> {
        let release = crate::at_bridge::at_resident_release(&mut self.at_slots, true)
            .expect("K resident release");
        assert_eq!((release.file, release.mark), (0, 0));
        fs::write(self.marker(), b"").map_err(|e| at_resident_text(33, &e.to_string()).into())
    }
}

pub(super) fn compile_resident_with(
    workspace: &Path,
    mut args: Vec<String>,
    wrapper: &DeviceWrapper,
    key: &str,
    work: &Path,
    cargo_home: Option<&Path>,
    waiting: impl FnOnce(),
    export: impl FnOnce(&Path, &Path) -> std::io::Result<u64>,
) -> Result<(PathBuf, bool, ResidentInputs)> {
    let first = at_resident_next(0, 1);
    let (raw, cuts) = at_compile_words(&args);
    let archive = at_compile_path(workspace, &raw, &cuts, false)?;
    let directory = at_compile_path(workspace, &raw, &cuts, true)?;
    let mut inputs = ResidentInputs::hold(&directory, key, waiting, first)?;
    let mut held = None;
    let mut output = None;
    let mut export = Some(export);
    let mut private = None;
    let mut error = String::new();
    let mut failure = None;
    let mut action = 5;
    loop {
        let observed = match action {
            5 => match store::lock(&at_resident_path(4, &directory, &[])?) {
                Ok(fd) => { held = Some(fd); 1 }
                Err(e) => { error = e.to_string(); 0 }
            },
            6 => match fs::remove_file(inputs.marker()) {
                Ok(()) => 1,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => 2,
                Err(e) => { error = e.to_string(); 0 }
            },
            7 => match store::remove_if_present(&inputs.directory) {
                Ok(()) => 1,
                Err(e) => { error = e.to_string(); 0 }
            },
            8 => {
                let (at, option) = at_compile_option(&raw, &cuts, false);
                args.insert(at, option);
                let mut run = || {
                    let mut cargo = archive_command(&mut args, wrapper, key)?;
                    cargo.env("CARGO_LOG", at_resident_text(1, ""));
                    if let Some(home) = cargo_home { cargo.env("CARGO_HOME", home); }
                    run_recipe_output(workspace, cargo, "cargo", &args)
                };
                match run() {
                    Ok(value) => { output = Some(value); 1 }
                    Err(e) => { failure = Some(e); 0 }
                }
            }
            9 => match cargo_configuration(&String::from_utf8_lossy(&output.as_ref().unwrap().stderr)) {
                Ok(paths) => {
                    assert!(crate::at_bridge::at_resident_configure(&mut inputs.at_slots, 1, 2)
                        .expect("K resident configuration"));
                    inputs.configuration = paths;
                    1
                }
                Err(e) => { failure = Some(e); 0 }
            },
            10 => match archive_fresh(&archive, &String::from_utf8_lossy(&output.as_ref().unwrap().stdout)) {
                None => 0,
                Some(false) => 1,
                Some(true) => 2,
            },
            11 | 12 => {
                let destination = at_resident_path(5, work, archive.as_os_str().as_encoded_bytes())?;
                match export.take().unwrap()(&archive, &destination) {
                    Ok(_) => { private = Some(destination); 1 }
                    Err(e) => { error = e.to_string(); 0 }
                }
            }
            13 | 14 => {
                drop(held);
                return Ok((private.expect("K private export"), action == 14, inputs));
            }
            15 => return Err(failure.expect("K resident command failure")),
            25 | 26 | 27 | 30 | 31 => return Err(at_resident_text(action, &error).into()),
            _ => panic!("invalid K resident request {action}"),
        };
        action = at_resident_next(action, observed);
    }
}

impl Drop for ResidentInputs {
    fn drop(&mut self) {
        let _ = crate::at_bridge::at_resident_release(&mut self.at_slots, false);
    }
}
