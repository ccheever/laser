fn candidates(base: &Path, directory: bool) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let raw = base.to_string_lossy();
    let mut buf = vec![0; raw.len() + 16];
    for index in 0.. {
        let n = k::ts_candidate(raw.as_bytes(), directory, index, &mut buf).unwrap();
        if n == -1 {
            break;
        }
        let part = std::str::from_utf8(&buf[..usize::try_from(n).unwrap()]).unwrap();
        paths.push(if directory {
            base.join(part)
        } else if index == 0 {
            base.to_owned()
        } else {
            part.into()
        });
    }
    paths
}
fn module_file_candidates(base: &Path) -> Vec<PathBuf> {
    candidates(base, false)
}
fn directory_index_candidates(dir: &Path) -> Vec<PathBuf> {
    candidates(dir, true)
}
