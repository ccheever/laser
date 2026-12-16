fn at_wrapper_path(role: u32, base: &Path, digest: &str) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let raw = base.as_os_str().as_encoded_bytes();
    let mut buf = vec![0; raw.len() + digest.len() + 64];
    let n = crate::at_bridge::at_catalogue_wrapper_path(role, raw, digest.as_bytes(), &mut buf)
        .expect("K wrapper location");
    assert!(n > 0 && n as usize <= buf.len());
    buf.truncate(n as usize);
    std::ffi::OsString::from_vec(buf).into()
}

fn at_wrapper_error(issue: u32, detail: &str) -> String {
    let mut buf = vec![0; detail.len() + 128];
    let n = crate::at_bridge::at_catalogue_wrapper_error(issue, detail.as_bytes(), &mut buf)
        .expect("K wrapper error");
    assert!(n > 0 && n as usize <= buf.len());
    buf.truncate(n as usize);
    String::from_utf8(buf).expect("K wrapper message")
}

impl DeviceWrapper {
    pub(super) fn read(workspace: &Path) -> Result<Vec<u8>> {
        fs::read(at_wrapper_path(5, workspace, ""))
            .map_err(|error| at_wrapper_error(1, &error.to_string()).into())
    }

    pub(super) fn publish(workspace: &Path, directory: &Path, bytes: &[u8]) -> Result<Self> {
        let root = workspace.as_os_str().as_encoded_bytes();
        let mut content = Vec::new();
        loop {
            let n = crate::at_bridge::at_wrapper_bytes(root, bytes, &mut content)
                .expect("K wrapper prelude");
            match n {
                -1 => return Err(at_wrapper_error(2, "").into()),
                -2 => return Err(at_wrapper_error(3, "").into()),
                _ if n as usize > content.len() => content.resize(n as usize, 0),
                _ => { content.truncate(n as usize); break; }
            }
        }
        let mut raw = [0; 64];
        assert!(crate::at_bridge::at_wrapper_digest(&content, &mut raw).expect("K wrapper digest"));
        let digest = std::str::from_utf8(&raw).unwrap().to_owned();
        let path = publish_wrapper(directory, &digest, &content)
            .map_err(|error| at_wrapper_error(5, &error.to_string()))?;
        Ok(Self { path, digest })
    }

    fn configure(&self, cargo: &mut Command, args: &mut Vec<String>) -> Result<()> {
        let path = self.path.as_os_str().as_encoded_bytes();
        let mut config = Vec::new();
        loop {
            let n = crate::at_bridge::at_archive_config(true, path, &mut config)
                .expect("K wrapper configuration");
            if n == 0 { return Err(at_wrapper_error(6, "").into()); }
            if n < 0 {
                config.resize(usize::try_from(-n).expect("K wrapper option length"), 0);
                continue;
            }
            config.truncate(n as usize);
            break;
        }
        let (raw, cuts) = at_compile_words(args);
        let (at, option) = at_compile_option(&raw, &cuts, true);
        args.splice(at..at, [option, String::from_utf8(config).expect("K wrapper config")]);
        cargo.env("RUSTC_WRAPPER", &self.path).env("RUSTC_WORKSPACE_WRAPPER", "");
        Ok(())
    }
}

fn publish_wrapper(directory: &Path, digest: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let lock = at_wrapper_path(1, directory, digest);
    let pending = at_wrapper_path(2, directory, digest);
    let staged = at_wrapper_path(3, directory, digest);
    let snapshot = at_wrapper_path(4, directory, digest);
    let mut held = None;
    let mut error = None;
    let mut actual = Vec::new();
    let mut file = false;
    let mut mode = 0;
    let mut phase = 0;
    let mut observed = 1;
    loop {
        phase = crate::at_bridge::at_catalogue_wrapper_step(phase, observed, file, mode, &actual, bytes)
            .expect("K wrapper publication");
        let result = match phase {
            1 => fs::create_dir_all(directory),
            2 => store::lock(&lock).map(|fd| held = Some(fd)),
            3 => match snapshot.try_exists() {
                Ok(exists) => { observed = if exists { 2 } else { 1 }; continue; }
                Err(e) => Err(e),
            },
            4 => store::remove_if_present(&pending),
            5 => fs::create_dir(&pending),
            6 => fs::write(&staged, bytes),
            7 => fs::set_permissions(&staged, fs::Permissions::from_mode(0o555)),
            8 => fs::hard_link(&staged, &snapshot),
            9 | 15 => {
                let _ = fs::remove_dir_all(&pending);
                observed = 1;
                continue;
            }
            10 => fs::symlink_metadata(&snapshot).map(|value| {
                file = value.is_file();
                mode = value.permissions().mode();
            }),
            11 => fs::read(&snapshot).map(|data| actual = data),
            12 => return Err(std::io::Error::other(at_wrapper_error(4, &snapshot.display().to_string()))),
            13 => return Ok(snapshot),
            14 => return Err(error.expect("K wrapper I/O failure")),
            _ => panic!("invalid K wrapper request {phase}"),
        };
        observed = match result {
            Ok(()) => 1,
            Err(e) => { error = Some(e); 0 }
        };
    }
}

pub(super) fn archive_command(
    args: &mut Vec<String>,
    wrapper: &DeviceWrapper,
    key: &str,
) -> Result<Command> {
    use crate::at_bridge as k;
    let (data, cuts) = at_compile_words(args);
    let mut scratch = vec![0; 4 + 2 * args.len()];
    let mut job = [k::AtArchiveCommand::default()];
    let request = k::at_catalogue_launch(&data, &cuts, cfg!(target_os = "macos"), &mut scratch, &mut job)
        .expect("K archive command");
    match request {
        1 => return Err("archive recipe lacks its directory".into()),
        2 => (),
        _ => panic!("invalid K command {request}"),
    }
    let row = job[0];
    let directory = &args[row.directory as usize];
    let mut build = Vec::new();
    loop {
        let n = k::at_archive_build_directory(directory.as_bytes(), key.as_bytes(), &mut build)
            .expect("K archive build directory");
        if n < 0 { build.resize((-n) as usize, 0); continue; }
        build.truncate(n as usize);
        break;
    }
    force_build_directory(args, std::str::from_utf8(&build).expect("K build directory UTF-8"));
    let mut cargo = match row.launcher {
        1 => tool_command("cargo"),
        2 => {
            let mut command = tool_command("xcrun");
            command.args(["/usr/bin/env", "cargo"]);
            command
        }
        _ => panic!("invalid K launcher"),
    };
    wrapper.configure(&mut cargo, args)?;
    Ok(cargo)
}
