fn edit_open(
    app: &Path,
    overlays: &[(PathBuf, String)],
    host: Option<&str>,
) -> Result<(PathBuf, PathBuf, Vec<(PathBuf, String)>, Sources), Refusal> {
    use std::{
        ffi::OsString,
        os::unix::ffi::{OsStrExt, OsStringExt},
    };
    let mut job = [0; 2];
    let mut root = None;
    let mut entry = None;
    let mut held = Vec::new();
    let mut graph = None;
    let count = u32::try_from(overlays.len()).unwrap();
    loop {
        let op = job[0];
        let slot = job[1] as usize;
        let mut path = Path::new("");
        let mut resolved = None;
        let mut reason = String::new();
        let ok = match op {
            0 => true,
            1 | 2 => {
                path = if op == 1 { app } else { &overlays[slot].0 };
                match path.canonicalize() {
                    Ok(p) => resolved = Some(p),
                    Err(e) => reason = e.to_string(),
                }
                resolved.is_some()
            }
            3 => {
                let root: &PathBuf = root.as_ref().unwrap();
                let result = Sources::read_contracts(root, &held, |err| {
                    compile_refusal(err, root, host).message().to_owned()
                });
                let ok = result.is_ok();
                graph = Some(result);
                ok
            }
            4 => return Ok((root.unwrap(), entry.unwrap(), held, graph.unwrap().unwrap())),
            6 => return Err(Refusal::Compile(graph.unwrap().err().unwrap())),
            _ => unreachable!(),
        };
        let mut dst = vec![0; 128];
        loop {
            let code = k::ses_edit_open(
                count,
                path.as_os_str().as_bytes(),
                resolved
                    .as_deref()
                    .map_or(&[], |p| p.as_os_str().as_bytes()),
                reason.as_bytes(),
                ok,
                &mut job,
                &mut dst,
            )
            .unwrap();
            if code == -1 {
                assert!(dst.len() < u32::MAX as usize);
                dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
                continue;
            }
            dst.truncate(code.try_into().unwrap());
            break;
        }
        assert_ne!(job, [op, slot as u32], "editing request did not advance");
        if job[0] == 5 {
            return Err(Refusal::Compile(String::from_utf8(dst).unwrap()));
        }
        let key = PathBuf::from(OsString::from_vec(dst));
        match op {
            1 => {
                root = resolved;
                entry = Some(key);
            }
            2 => held.push((key, overlays[slot].1.clone())),
            _ => (),
        }
    }
}
