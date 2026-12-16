fn edit_path_bytes(path: &Path) -> &[u8] {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes()
}

fn edit_failure(app: &Path, mut request: impl FnMut(&[u8], bool, &mut [u8]) -> i64) -> Refusal {
    let mut dst = vec![0; 128];
    let mut canonical = None;
    loop {
        let root = canonical.as_deref().map_or(&[][..], edit_path_bytes);
        match request(root, canonical.is_some(), &mut dst) {
            -2 if canonical.is_none() => {
                canonical = Some(app.canonicalize().unwrap_or_else(|_| app.to_owned()));
            }
            -1 => {
                assert!(dst.len() < u32::MAX as usize);
                dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0)
            }
            n => {
                dst.truncate(n.try_into().unwrap());
                return Refusal::Compile(String::from_utf8(dst).unwrap());
            }
        }
    }
}

pub fn input_refusal(app: &Path, host: Option<&str>, path: &Path, reason: &str) -> Refusal {
    edit_failure(app, |root, resolved, dst| {
        k::ses_edit_input_refusal(
            edit_path_bytes(app),
            root,
            host.unwrap_or_default().as_bytes(),
            edit_path_bytes(path),
            reason.as_bytes(),
            host.is_some(),
            resolved,
            dst,
        )
        .unwrap()
    })
}

pub fn compile_refusal(error: contract::CompileError, app: &Path, host: Option<&str>) -> Refusal {
    let mut related = Vec::new();
    for row in &error.related {
        if let Some(path) = &row.file {
            let bytes = edit_path_bytes(path);
            related.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
            related.extend(bytes);
        } else {
            related.extend(u32::MAX.to_le_bytes());
        }
    }
    edit_failure(app, |root, resolved, dst| {
        k::ses_edit_compile_refusal(
            edit_path_bytes(app),
            root,
            host.unwrap_or_default().as_bytes(),
            error.id.as_bytes(),
            error.message.as_bytes(),
            error.file.as_deref().map_or(&[], edit_path_bytes),
            &related,
            host.is_some(),
            resolved,
            error.file.is_some(),
            dst,
        )
        .unwrap()
    })
}
