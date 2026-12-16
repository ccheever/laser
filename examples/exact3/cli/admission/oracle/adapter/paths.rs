fn style_id_by_key(name: &str) -> Option<StyleId> {
    let wire = k::xcli_admit_lookup(name.as_bytes(), true).unwrap();
    StyleId::from_bit(wire)
}

fn prop_id_by_key(name: &str) -> Option<u16> {
    u16::try_from(k::xcli_admit_lookup(name.as_bytes(), false).unwrap()).ok()
}

pub(super) fn rel_display(cwd: &Path, file: &str) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut path = std::path::PathBuf::new();
    let mut base = cwd.to_owned();
    let mut phase = 0;
    let mut dst = vec![0; file.len()];
    loop {
        let result = k::xcli_admit_display(
            file.as_bytes(),
            path.as_os_str().as_bytes(),
            base.as_os_str().as_bytes(),
            phase,
            &mut dst,
        )
        .unwrap();
        match result {
            -3 => {
                phase = match Path::new(file).canonicalize() {
                    Ok(p) => {
                        path = p;
                        1
                    }
                    Err(_) => 3,
                }
            }
            -4 => {
                phase = match cwd.canonicalize() {
                    Ok(b) => {
                        base = b;
                        2
                    }
                    Err(_) => 3,
                }
            }
            -1 => dst.resize(3 * path.as_os_str().len() + file.len() + 16, 0),
            n => {
                dst.truncate(usize::try_from(n).unwrap());
                return String::from_utf8(dst).unwrap();
            }
        }
    }
}
