fn archive_fresh(archive: &Path, output: &str) -> Option<bool> {
    use std::os::unix::ffi::OsStrExt;
    let mut tape = vec![0; output.len()];
    let mut canonical = vec![0; output.len() + 128];
    let mut name = vec![0; canonical.len()];
    loop {
        let code = crate::at_bridge::at_catalogue_fresh(
            archive.as_os_str().as_bytes(), output.as_bytes(), &mut tape, &mut canonical, &mut name,
        ).expect("K archive freshness");
        match code {
            0 => return None,
            1 => return Some(false),
            2 => return Some(true),
            3 => {
                canonical.resize(canonical.len() * 2, 0);
                name.resize(canonical.len(), 0);
            }
            _ => panic!("unexpected K archive result {code}"),
        }
    }
}
