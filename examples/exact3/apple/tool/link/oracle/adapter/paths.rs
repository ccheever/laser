use super::swift_link::k;
use super::*;
use std::os::unix::ffi::{OsStrExt, OsStringExt};

pub(super) fn bytes(
    mut write: impl FnMut(&mut [u8]) -> std::result::Result<i64, k::LaserError>,
) -> Vec<u8> {
    let mut dst = vec![0; 512];
    let mut n = write(&mut dst).unwrap();
    if n < 0 {
        dst.resize((-n) as usize, 0);
        n = write(&mut dst).unwrap();
    }
    assert!(n > 0 && n as usize <= dst.len());
    dst.truncate(n as usize);
    dst
}

pub fn catalogue_archive(simulator: bool, directory: &str, piece: &str) -> Result<PathBuf> {
    let store = catalogue::read(simulator)?;
    Ok(std::ffi::OsString::from_vec(bytes(|dst| {
        k::at_link_catalogue_archive(
            store.as_os_str().as_bytes(),
            directory.as_bytes(),
            piece.as_bytes(),
            simulator,
            dst,
        )
    }))
    .into())
}

pub(super) fn source_paths(args: &mut Vec<String>, out: &Path, sdk: &str) {
    append_paths(args, false, &out.to_string_lossy(), sdk, &mut [0; 14]);
}

pub(super) fn link_paths(args: &mut Vec<String>) {
    append_paths(args, true, "", "", &mut [0; 4]);
}

fn append_paths(args: &mut Vec<String>, link: bool, output: &str, sdk: &str, ends: &mut [u32]) {
    let data = bytes(|dst| {
        k::at_link_path_args(
            link,
            root().to_string_lossy().as_bytes(),
            output.as_bytes(),
            sdk.as_bytes(),
            ends,
            dst,
        )
    });
    let mut start = 0;
    for &end in ends.iter() {
        args.push(String::from_utf8(data[start..end as usize].to_vec()).unwrap());
        start = end as usize + 1;
    }
}

fn environment(path: &Path, detail: &str) -> Failure {
    Failure::Environment(
        String::from_utf8(bytes(|dst| {
            k::at_link_environment(path.to_string_lossy().as_bytes(), detail.as_bytes(), dst)
        }))
        .unwrap(),
    )
}

fn request(base: &Path, job: &mut [u32; 3]) -> PathBuf {
    base.join(std::ffi::OsString::from_vec(bytes(|d| {
        k::at_link_read(job, d)
    })))
}

pub fn fold_sdk_source(sdk: &str) -> Result<PathBuf> {
    let mut job = [5, 0, 0];
    let path = request(Path::new(sdk), &mut job);
    let token = job[1];
    let read = fs::read(&path);
    match k::at_link_read_done(&mut job, token, read.is_ok()).unwrap() {
        2 => (),
        3 => return Err(environment(&path, &read.unwrap_err().to_string())),
        _ => unreachable!(),
    }
    let data = read.unwrap();
    let mut scratch = vec![0; data.len()];
    let mut status = [0];
    let answer = String::from_utf8(bytes(|d| {
        k::at_fold_sdk_source(&data, &mut scratch, &mut status, d)
    }))
    .unwrap();
    if status[0] > 2 {
        return Err(environment(&path, &answer));
    }
    Ok(root().join(answer))
}

pub(super) fn list_fixtures(app_dir: &Path) -> Result<String> {
    let mut job = [0; 3];
    let mut out = Vec::new();
    let mut scratch = Vec::new();
    loop {
        let read = fs::read_to_string(request(app_dir, &mut job));
        let token = job[1];
        let next = k::at_link_read_done(&mut job, token, read.is_ok()).unwrap();
        match next {
            1 | 2 => (),
            3 => return Err(read.unwrap_err().to_string().into()),
            _ => unreachable!(),
        }
        let text = read.unwrap();
        let mut rest = text.as_str();
        let mut first = true;
        loop {
            // Split only at UTF-8 boundaries. All JSON punctuation and
            // escaping stay in K, even when a field spans many ABI calls.
            let n = rest.floor_char_boundary(65536);
            let (part, tail) = rest.split_at(n);
            scratch.resize(2 + 6 * n, 0);
            out.extend(bytes(|dst| {
                k::at_link_fixture_part(
                    token,
                    first,
                    tail.is_empty(),
                    part.as_bytes(),
                    &mut scratch,
                    dst,
                )
            }));
            if tail.is_empty() {
                break;
            }
            rest = tail;
            first = false;
        }
        if next == 2 {
            return Ok(String::from_utf8(out).unwrap());
        }
    }
}

#[doc(hidden)]
pub fn build_scroll_only_automation_seed(app: &str, source: &Path) -> Result<Product> {
    let mut a = [0; 6];
    assert!(k::at_link_scroll_seed(&mut a).unwrap());
    let action = match a[5] {
        9 => BuildAction::LinkScrollOnlyAutomationSeed,
        _ => unreachable!(),
    };
    app_product_at(
        Options {
            simulator: a[0] != 0,
            development: a[1] != 0,
            reference: a[2] != 0,
        },
        (app, source),
        a[3] != 0,
        a[4] != 0,
        None,
        action,
        None,
    )
}
