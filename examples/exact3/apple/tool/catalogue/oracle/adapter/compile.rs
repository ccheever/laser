fn at_compile_words(args: &[String]) -> (Vec<u8>, Vec<u32>) {
    let mut raw = Vec::new();
    let mut cuts = vec![0];
    for arg in args {
        raw.extend_from_slice(arg.as_bytes());
        cuts.push(u32::try_from(raw.len()).expect("K argument byte range"));
    }
    (raw, cuts)
}

fn at_compile_option(raw: &[u8], cuts: &[u32], config: bool) -> (usize, String) {
    let mut index = [0];
    let mut buf = [0; 32];
    let size = crate::at_bridge::at_catalogue_option(raw, cuts, config, &mut index, &mut buf)
        .expect("K argument insertion");
    assert!(size > 0);
    (index[0] as usize, std::str::from_utf8(&buf[..size as usize]).unwrap().to_owned())
}

fn at_compile_frame(mut write: impl FnMut(&mut [u8]) -> i64) -> Result<(u8, PathBuf)> {
    use std::os::unix::ffi::OsStringExt;
    let mut out = Vec::new();
    loop {
        let n = write(&mut out);
        if n < 0 {
            out.resize(usize::try_from(-n).expect("K path size"), 0);
            continue;
        }
        assert!(n > 0);
        out.truncate(n as usize);
        let tag = out.remove(0);
        if tag == 4 { return Err(String::from_utf8(out).expect("K path error").into()); }
        return Ok((tag, std::ffi::OsString::from_vec(out).into()));
    }
}

fn at_compile_path(workspace: &Path, raw: &[u8], cuts: &[u32], directory: bool) -> Result<PathBuf> {
    let (_, path) = at_compile_frame(|out| crate::at_bridge::at_catalogue_archive_path(
        workspace.as_os_str().as_encoded_bytes(), raw, cuts, directory, out,
    ).expect("K archive location"))?;
    Ok(path)
}

pub(super) fn force_build_directory(args: &mut Vec<String>, directory: &str) {
    let (raw, cuts) = at_compile_words(args);
    let (at, option) = at_compile_option(&raw, &cuts, true);
    let mut out = Vec::new();
    loop {
        let n = crate::at_bridge::at_archive_config(false, directory.as_bytes(), &mut out)
            .expect("K build directory");
        if n < 0 {
            out.resize(usize::try_from(-n).expect("K build config size"), 0);
            continue;
        }
        assert!(n > 0);
        out.truncate(n as usize);
        args.splice(at..at, [option, String::from_utf8(out).expect("K build config UTF-8")]);
        return;
    }
}

pub(super) fn compile_archive(
    workspace: &Path,
    args: &mut Vec<String>,
    loader: &[PathBuf],
    jobs: Option<usize>,
    wrapper_bytes: &[u8],
) -> Result<String> {
    use crate::at_bridge as k;
    let mut action = k::at_catalogue_compile(0, 0).expect("K archive start");
    let (raw, cuts) = at_compile_words(args);
    let archive = at_compile_path(workspace, &raw, &cuts, false)?;
    let (at, option) = at_compile_option(&raw, &cuts, false);
    args.insert(at, option);
    let (raw, cuts) = at_compile_words(args);
    let target = at_compile_path(workspace, &raw, &cuts, true)?;
    let (request, dir) = at_compile_frame(|out| k::at_catalogue_wrapper(
        &raw, &cuts, target.as_os_str().as_encoded_bytes(), out,
    ).expect("K archive wrapper"))?;
    let wrapper = match request {
        0 => None,
        1 => Some(DeviceWrapper::publish(workspace, &dir, wrapper_bytes)?),
        _ => panic!("unexpected K wrapper request {request}"),
    };
    let mut command = None;
    let mut detail = String::new();
    let mut phase = 0;
    loop {
        let observed = match action {
            1 | 3 => {
                let run = || {
                    let mut cargo = recipe_runner::cargo(jobs);
                    let mut argv = args.clone();
                    if let Some(wrapper) = &wrapper {
                        wrapper.configure(&mut cargo, &mut argv)?;
                    }
                    run_catalogue_command(workspace, cargo, "cargo", &argv, loader)
                };
                command = Some(run());
                match command.as_ref().unwrap() {
                    Ok(output) => match archive_fresh(&archive, output) {
                        None => 0,
                        Some(false) => 1,
                        Some(true) => 2,
                    },
                    Err(_) => 3,
                }
            }
            2 => match store::remove_if_present(&target) {
                Ok(()) => 0,
                Err(error) => { detail = error.to_string(); 3 }
            },
            4 | 6 => return command.expect("K command receipt"),
            5 => {
                let mut buf = vec![0; detail.len() + 128];
                let n = k::at_catalogue_compile_error(phase, detail.as_bytes(), &mut buf)
                    .expect("K archive diagnostic");
                assert!(n > 0 && n as usize <= buf.len());
                buf.truncate(n as usize);
                return Err(String::from_utf8(buf).expect("K archive diagnostic UTF-8").into());
            }
            _ => panic!("unexpected K compile request {action}"),
        };
        phase = action;
        action = k::at_catalogue_compile(phase, observed).expect("K archive completion");
    }
}
