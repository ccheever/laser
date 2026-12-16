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

    baseline_pages(all, pin, 4096)
}

// A page holds only OS basenames and fixed-width timestamps. No packet
// offset or result ID counts bytes or entries from a preceding page.
fn baseline_pages(
    all: Vec<(PathBuf, std::time::SystemTime)>,
    pin: Option<&str>,
    page: usize,
) -> Vec<(PathBuf, std::time::SystemTime)> {
    if all.len() <= page {
        return baseline_page(&all, pin);
    }
    let mut rows = Vec::new();
    for batch in all.chunks(page) {
        for (path, time) in baseline_page(batch, None) {
            rows.push((time_key(time), path, time));
        }
    }
    let ordered = crate::fe::ordered(rows, true, |(key, path, _)| {
        (&key[4..], path.file_name().unwrap().as_encoded_bytes())
    });
    let mut result = Vec::new();
    let mut rank = 0;
    for (_, path, time) in ordered {
        if let Some(pin) = pin {
            let name = path.file_name().unwrap().as_encoded_bytes();
            match ffi::cli_fe_prune(rank, name, pin.as_bytes()).unwrap() {
                0 => continue,
                1 => {
                    rank += 1;
                    continue;
                }
                2 => (),
                _ => unreachable!(),
            }
        }
        result.push((path, time));
    }
    result
}
fn baseline_page(
    all: &[(PathBuf, std::time::SystemTime)],
    pin: Option<&str>,
) -> Vec<(PathBuf, std::time::SystemTime)> {
    let mut ids = vec![0; all.len()];
    let count = usize::try_from(match pin {
        Some(name) => ffi::cli_fe_evict(&eviction_fields(all, name), &mut ids).unwrap(),
        None => ffi::cli_kept(&entries(all), &mut ids).unwrap(),
    })
    .unwrap();
    ids[..count]
        .iter()
        .map(|&i| all[i as usize].clone())
        .collect()
}
