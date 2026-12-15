fn manifest_part(text: &str, base: &Path, mode: u32) -> Result<String, String> {
    let root = base.as_os_str().as_encoded_bytes();
    let mut dst = vec![0; crate::extent(text.len() + root.len(), 8, 1024)?];
    let mut buf = vec![0; dst.len()];
    let mut events = vec![0; crate::extent(text.len(), 13, 26)?];
    let mut decoded = vec![0; text.len() + root.len() + 2];
    loop {
        let n = ffi::ec_cargo(
            text.as_bytes(),
            root,
            mode,
            &mut events,
            &mut decoded,
            &mut dst,
            &mut buf,
        )
        .unwrap();
        if n == u32::MAX - 3 {
            // No output was published. Only the expanded destination grows.
            dst.resize(crate::extent(dst.len(), 2, 0)?, 0);
            continue;
        }
        return match n {
            0 if mode == 0 => Err("missing package name".into()),
            4294967291 if mode == 0 => Ok(String::new()),
            u32::MAX => Err("invalid Cargo manifest".into()),
            4294967293 => Err("Cargo requires a table for crates.io patches".into()),
            4294967294 => Err("Cargo patch paths must be strings".into()),
            _ => {
                dst.truncate(n as usize);
                String::from_utf8(dst).map_err(|e| e.to_string())
            }
        };
    }
}
fn package(manifest: &str) -> Option<String> {
    manifest_part(manifest, Path::new(""), 0).ok()
}
fn manifest_path_deps(manifest: &str) -> Result<Vec<PathBuf>, String> {
    Ok(manifest_part(manifest, Path::new(""), 1)?
        .split_terminator('\0')
        .map(PathBuf::from)
        .collect())
}
pub fn patches(manifest: &str, tree: &Path) -> Result<String, String> {
    manifest_part(manifest, tree, 2)
}
fn carrier_manifest(
    data: &Path,
    package: &str,
    tree: &Path,
    manifest: &str,
) -> Result<String, String> {
    let patches = patches(manifest, tree)?;
    let data = data.as_os_str().as_encoded_bytes();
    let carrier = tree.join("engine/carrier");
    let carrier = carrier.as_os_str().as_encoded_bytes();
    let mut dst = vec![
        0;
        crate::extent(
            data.len() + carrier.len() + package.len(),
            6,
            u32::try_from(crate::extent(patches.len(), 1, 512)?).unwrap()
        )?
    ];
    let n = ffi::ec_runner(
        data,
        package.as_bytes(),
        carrier,
        patches.as_bytes(),
        &mut dst,
    )
    .unwrap();
    if n == u32::MAX {
        return Err("invalid path".into());
    }
    dst.truncate(n as usize);
    String::from_utf8(dst).map_err(|e| e.to_string())
}
