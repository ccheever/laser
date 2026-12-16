fn joined(app: &Path, file: &str) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let app = app.as_os_str().as_encoded_bytes();
    let mut dst = vec![0; app.len() + file.len() + 1];
    let n = k::sw_join_path(app, file.as_bytes(), &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    std::ffi::OsString::from_vec(dst).into()
}

fn selected_path(path: Option<&Path>, selected: &Path) -> bool {
    k::sw_selected_path(
        path.is_some(),
        path.map_or(&[][..], |p| p.as_os_str().as_encoded_bytes()),
        selected.as_os_str().as_encoded_bytes(),
    )
    .unwrap()
}

fn overlays(
    items: Vec<(PathBuf, String)>,
    target: Option<&Path>,
    after: &str,
) -> Vec<(PathBuf, String)> {
    let mut pool = Vec::new();
    let mut paths = Vec::with_capacity(items.len());
    for (path, _) in &items {
        let bytes = path.as_os_str().as_encoded_bytes();
        paths.push(k::SesSourcePath {
            start: pool.len().try_into().unwrap(),
            size: bytes.len().try_into().unwrap(),
        });
        pool.extend_from_slice(bytes);
    }
    let key = target.map_or(&[][..], |p| p.as_os_str().as_encoded_bytes());
    let mut rows = vec![0; items.len() * 2];
    let mut matches = vec![0; items.len()];
    let n = k::sw_overlay_paths(
        target.is_none(),
        &paths,
        &pool,
        key,
        &mut matches,
        &mut rows,
    )
    .unwrap();
    assert_ne!(n, -1, "the publication holds the edited source");
    assert!(n >= 0);
    rows[..n as usize * 2]
        .chunks_exact(2)
        .map(|r| {
            let path = items[r[0] as usize - 1].0.clone();
            let text = match r[1] {
                0 => after.to_owned(),
                id => items[id as usize - 1].1.clone(),
            };
            (path, text)
        })
        .collect()
}
