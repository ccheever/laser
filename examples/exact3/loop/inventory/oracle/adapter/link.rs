pub(crate) fn resolve_link(root: &Path, name: &str) -> Result<String, String> {
    project_link(root, name, root.join(name).canonicalize())
}

fn project_link(root: &Path, name: &str, result: std::io::Result<PathBuf>) -> Result<String, String> {
    use std::os::unix::ffi::OsStrExt;
    let message;
    let target = match &result {
        Ok(path) => path.as_os_str().as_bytes(),
        Err(e) => {
            message = e.to_string();
            message.as_bytes()
        }
    };
    let mut dst = vec![0; target.len()];
    loop {
        let reply = crate::inventory::lo_inventory_resolve_link(
            root.as_os_str().as_bytes(), name.as_bytes(), target, result.is_err(), &mut dst,
        ).unwrap();
        let size = (reply >> 1) as usize;
        if size > dst.len() {
            dst.resize(size, 0);
            continue;
        }
        dst.truncate(size);
        let text = String::from_utf8(dst).unwrap();
        return if reply & 1 == 0 { Ok(text) } else { Err(text) };
    }
}
