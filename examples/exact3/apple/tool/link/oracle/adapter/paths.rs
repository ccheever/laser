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
    let root = root().display().to_string();
    let output = out.display().to_string();
    let data =
        bytes(|d| k::at_link_source_paths(root.as_bytes(), output.as_bytes(), sdk.as_bytes(), d));
    let mut rest = data.as_slice();
    for (index, len) in [root.len(), output.len(), sdk.len(), 0]
        .into_iter()
        .enumerate()
    {
        for skip in [0, len, 0, len].iter().take(if index == 3 { 2 } else { 4 }) {
            let end = rest[*skip..]
                .iter()
                .position(|b| *b == 0)
                .map_or(rest.len(), |n| n + skip);
            args.push(String::from_utf8(rest[..end].to_vec()).unwrap());
            rest = rest.get(end + 1..).unwrap_or_default();
        }
    }
    assert!(rest.is_empty());
}

pub(super) fn link_paths(args: &mut Vec<String>) {
    let data = bytes(|d| k::at_link_paths(root().to_string_lossy().as_bytes(), d));
    args.extend(
        data.splitn(4, |b| *b == 0)
            .map(|s| String::from_utf8(s.to_vec()).unwrap()),
    );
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
        3 => {
            return Err(Failure::Environment(format!(
                "{}: {}",
                path.display(),
                read.unwrap_err()
            )))
        }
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
        return Err(Failure::Environment(format!(
            "{}: {answer}",
            path.display()
        )));
    }
    Ok(root().join(answer))
}

pub(super) fn list_fixtures(app_dir: &Path) -> Result<String> {
    let mut rows = vec![];
    let mut job = [0; 3];
    loop {
        let read = fs::read_to_string(request(app_dir, &mut job));
        let token = job[1];
        let next = k::at_link_read_done(&mut job, token, read.is_ok()).unwrap();
        match next {
            1 | 2 => rows.push(read.unwrap().into_bytes()),
            3 => return Err(read.unwrap_err().to_string().into()),
            _ => unreachable!(),
        }
        if next == 2 {
            break;
        }
    }
    let mut scratch = vec![0; 2 + 6 * rows.iter().map(Vec::len).max().unwrap()];
    Ok(String::from_utf8(bytes(|d| {
        k::at_link_fixtures(
            &rows[0],
            &rows[1],
            &rows[2],
            &rows[3],
            &rows[4],
            &mut scratch,
            d,
        )
    }))
    .unwrap())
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
