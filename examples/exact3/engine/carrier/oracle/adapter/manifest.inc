fn manifest_part(text: &str, base: &Path, mode: u32) -> Result<String, String> {
    let root = base.as_os_str().as_encoded_bytes();
    // K slices are u32. Start at the reservation the reader documents and
    // grow on a capacity status, never past u32::MAX (R12).
    let mut dst = vec![0; capped(text.len() + root.len(), 8, 1024)];
    let mut buf = vec![0; dst.len()];
    let mut events = vec![0; capped(text.len(), 16, 32)];
    let mut decoded = vec![0; capped(text.len() + root.len(), 1, 2)];
    let mut error = false;
    loop {
        let n = if error {
            ffi::ec_cargo_error(text.as_bytes(), root, &mut events, &mut decoded, &mut dst, &mut buf)
        } else {
            ffi::ec_cargo(text.as_bytes(), root, mode, &mut events, &mut decoded, &mut dst, &mut buf)
        }
        .unwrap();
        if n == u32::MAX - 3 {
            // No output was published. dst and scratch grow together.
            dst.resize(grown(dst.len())?, 0);
            buf.resize(dst.len(), 0);
            continue;
        }
        if n == u32::MAX - 6 {
            events.resize(grown(events.len())?, 0);
            continue;
        }
        if error {
            if n as usize > dst.len() {
                return Err(format!("K wrote no text for the refusal (status {n})"));
            }
            dst.truncate(n as usize);
            return Err(String::from_utf8(dst).map_err(|e| e.to_string())?);
        }
        return match n {
            0 if mode == 0 => Err("missing package name".into()),
            4294967291 if mode == 0 => Ok(String::new()),
            u32::MAX if mode == 0 => Err("invalid Cargo manifest".into()),
            u32::MAX | 4294967288 => {
                // K writes Rust's text for the refusal.
                error = true;
                continue;
            }
            4294967293 => Err("Cargo requires a table for crates.io patches".into()),
            4294967294 => Err("Cargo patch paths must be strings".into()),
            _ => {
                dst.truncate(n as usize);
                String::from_utf8(dst).map_err(|e| e.to_string())
            }
        };
    }
}
fn capped(count: usize, stride: u32, prefix: u32) -> usize {
    crate::extent(count, stride, prefix).unwrap_or(u32::MAX as usize)
}
fn grown(len: usize) -> Result<usize, String> {
    if len >= u32::MAX as usize {
        return Err("K slice length exceeds u32".into());
    }
    Ok(crate::extent(len, 2, 0).unwrap_or(u32::MAX as usize))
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
