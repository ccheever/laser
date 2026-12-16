use session_bindings::ffi as k;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

fn os_result<T>(r: &io::Result<T>) -> u32 {
    match r {
        Ok(_) => 0,
        Err(e) if e.kind() == io::ErrorKind::NotFound => 1,
        Err(_) => 2,
    }
}

fn resolve_key(kind: u32, path: &Path) -> Option<PathBuf> {
    let raw = path.as_os_str().as_bytes();
    let mut reply = PathBuf::new();
    let mut dst = vec![0; raw.len()];
    let (mut phase, mut answer) = (0, 0);
    loop {
        let step = k::cli_cx_key_step(
            kind,
            phase,
            answer,
            raw,
            reply.as_os_str().as_bytes(),
            &mut dst,
        )
        .unwrap();
        let p = Path::new(OsStr::from_bytes(&dst[..step.progress as usize]));
        match step.status {
            0 => return Some(p.to_owned()),
            1 => return None,
            2 => {
                dst.resize(step.remaining as usize, 0);
                continue;
            }
            4 => phase = step.value,
            _ => panic!("key request {step:?}"),
        }
        answer = match phase {
            1 | 3 => {
                let result = p.canonicalize();
                let code = os_result(&result);
                reply = result.unwrap_or_default();
                code
            }
            2 => os_result(&fs::symlink_metadata(p)),
            4 => u32::from(!p.is_dir()),
            _ => unreachable!(),
        }
    }
}
pub(crate) fn contract_key(path: &Path) -> PathBuf {
    resolve_key(0, path).unwrap()
}
pub(crate) fn missing_file_key(path: &Path) -> Option<PathBuf> {
    resolve_key(1, path)
}
pub(crate) fn design_key(path: &Path) -> PathBuf {
    resolve_key(2, path).unwrap()
}

fn equal(a: &Path, b: &Path) -> bool {
    k::cli_session_path_order(a.as_os_str().as_bytes(), b.as_os_str().as_bytes()).unwrap() == 0
}

fn design_matches(held: &Path, path: &Path, advance: bool) -> bool {
    k::cli_cx_design_loan(
        held.as_os_str().as_bytes(),
        path.as_os_str().as_bytes(),
        advance,
    )
    .unwrap()
        == u32::from(advance)
}
