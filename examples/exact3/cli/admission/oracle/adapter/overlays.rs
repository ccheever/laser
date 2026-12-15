use crate::{bridge::library as k, parse::Reader};
use std::os::unix::ffi::OsStrExt;

pub(super) fn read(cwd: &Path, reader: impl std::io::Read) -> Result<CompileSession, String> {
    let json = super::read_bounded_stdin(reader, super::MAX_CHECK_STDIN_BYTES)
        .map_err(|error| format!("Cannot read Contract buffers: {error}"))?;
    let mut tmp = vec![0; json.len()];
    let mut dst = vec![0; json.len() + 128];
    let n = loop {
        match k::xcli_check_buffers(json.as_bytes(), &mut tmp, &mut dst).unwrap() {
            -1 => dst.resize(dst.len() * 2, 0),
            n => break usize::try_from(n).unwrap(),
        }
    };
    // Alternate serde representations and exact parse errors remain
    // available on rejected documents. Accepted sets use K directly.
    let mut session = CompileSession::new();
    if n == 0 {
        let set: BufferSet = serde_json::from_str(&json)
            .map_err(|error| format!("Invalid Contract buffer set: {error}"))?;
        for b in set.buffers {
            install(&mut session, cwd, &b.path, b.source)?;
        }
    } else {
        let mut r = Reader(&dst[..n]);
        for _ in 0..r.num() {
            let name = r.text();
            install(&mut session, cwd, Path::new(&name), r.text())?;
        }
        assert!(r.0.is_empty());
    }
    Ok(session)
}

fn install(
    session: &mut CompileSession,
    cwd: &Path,
    written: &Path,
    source: String,
) -> Result<(), String> {
    let cwd = cwd.as_os_str().as_bytes();
    let mut path = written.to_path_buf();
    let mut reply = 0;
    let size = 3 * (cwd.len() + written.as_os_str().as_bytes().len() + 1) + 128;
    let mut tmp = vec![0; size];
    let mut dst = vec![0; size];
    loop {
        let n = k::xcli_check_overlay(cwd, path.as_os_str().as_bytes(), reply, &mut tmp, &mut dst)
            .unwrap();
        let mut r = Reader(&dst[..usize::try_from(n).unwrap()]);
        match r.num() {
            0 => return Err(r.text()),
            1 => {
                path = PathBuf::from(std::ffi::OsStr::from_bytes(r.0));
                reply = if session.contract_overlay(&path).is_some() {
                    2
                } else {
                    1
                };
            }
            2 => {
                session.set_contract_overlay(path, source);
                return Ok(());
            }
            _ => unreachable!(),
        }
    }
}
