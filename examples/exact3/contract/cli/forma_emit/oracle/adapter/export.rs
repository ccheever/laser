use crate::fe::ffi;

pub fn baselines(design: &Path) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    let data = crate::fe::call(ffi::cli_baselines, design.as_os_str().as_bytes());
    Path::new(std::ffi::OsStr::from_bytes(&data)).to_owned()
}

fn kept_files(dir: &Path) -> Vec<(PathBuf, std::time::SystemTime)> {
    baseline_files(dir, None)
}
fn baseline_files(dir: &Path, pin: Option<&str>) -> Vec<(PathBuf, std::time::SystemTime)> {
    let all: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| Some((e.path(), e.metadata().ok()?.modified().ok()?)))
        .collect();

    let mut ids = vec![0; all.len()];
    let count = usize::try_from(match pin {
        Some(name) => ffi::cli_fe_evict(&eviction_fields(&all, name), &mut ids).unwrap(),
        None => ffi::cli_kept(&entries(&all), &mut ids).unwrap(),
    })
    .unwrap();
    ids[..count]
        .iter()
        .map(|&i| all[i as usize].clone())
        .collect()
}
