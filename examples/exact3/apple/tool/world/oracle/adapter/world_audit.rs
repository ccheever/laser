use super::k;
use crate::Result;
#[cfg(test)]
use std::{collections::BTreeSet, ops::Range};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WorldRendererPolicy {
    Baked,
    None,
}

pub(super) fn bake_target_name(target: &str) -> Result<&'static str> {
    let b = k::bytes(|d| k::at_world_bake_target(target.as_bytes(), d))?;
    Ok(match b.as_slice() {
        b"ios-sim" => "ios-sim",
        b"ios" => "ios",
        b"macos" => "macos",
        _ => unreachable!(),
    })
}
pub(super) fn shader_bundle_filename(i: usize) -> String {
    k::as_text(k::bytes(|d| k::at_world_filename(i as u64, false, d)).unwrap())
}
pub(super) fn asset_bundle_filename(i: usize) -> String {
    k::as_text(k::bytes(|d| k::at_world_filename(i as u64, true, d)).unwrap())
}
pub(super) fn merged_encoded_rustflags(
    encoded: Option<&str>,
    plain: Option<&str>,
    extra: &[&str],
) -> String {
    let args = k::frame(extra);
    k::as_text(
        k::bytes(|d| {
            k::at_world_flags(
                encoded.unwrap_or_default().as_bytes(),
                plain.unwrap_or_default().as_bytes(),
                &args,
                d,
            )
        })
        .unwrap(),
    )
}
fn manifest(dir: &Path, pkg: &str, assets: bool) -> Result<u8> {
    let mut j = [0; 17];
    j[0] = 1;
    let mut c = [0; 8];
    let mut text = String::new();
    let mut path = PathBuf::new();
    loop {
        let reply = k::tape(text.len(), |e, t, d| {
            k::at_world_metadata(
                &mut j,
                &c,
                text.as_bytes(),
                pkg.as_bytes(),
                &k::display(&path),
                assets,
                e,
                t,
                d,
            )
        })?;
        c = [0; 8];
        c[..4].copy_from_slice(&j[9..13]);
        match j[11] {
            0 => return Ok(reply[0]),
            8 => {
                path = dir.join(k::as_text(reply));
                match fs::read_to_string(&path) {
                    Ok(s) => text = s,
                    Err(e) => {
                        c[5] = 1;
                        text = e.to_string();
                    }
                }
            }
            4 => c[4] = dir.join(k::as_text(reply)).is_file() as u64,
            _ => unreachable!(),
        }
    }
}
pub(super) fn resolve_renderer_policy(dir: &Path, pkg: &str) -> Result<WorldRendererPolicy> {
    Ok(match manifest(dir, pkg, false)? {
        0 => WorldRendererPolicy::Baked,
        1 => WorldRendererPolicy::None,
        _ => unreachable!(),
    })
}
pub(super) fn world_requires_assets(dir: &Path, pkg: &str) -> Result<bool> {
    Ok(manifest(dir, pkg, true)? != 0)
}
pub(super) fn verify_asset_bundle_magic(s: &[u8], pkg: &str, path: &Path) -> Result<()> {
    k::bytes(|d| k::at_world_bundle(true, false, s, pkg.as_bytes(), &k::display(path), d)).map(drop)
}
#[cfg(test)]
pub(super) fn require_verifier_success(
    ok: bool,
    pkg: &str,
    target: &str,
    path: &Path,
) -> Result<()> {
    k::bytes(|d| {
        k::at_world_bundle(
            false,
            ok,
            target.as_bytes(),
            pkg.as_bytes(),
            &k::display(path),
            d,
        )
    })
    .map(drop)
}
#[cfg(test)]
pub(super) fn expected_world_exports(s: impl AsRef<str>) -> Result<BTreeSet<String>> {
    Ok(k::strings(&k::bytes(|d| {
        k::at_world_exports(s.as_ref().as_bytes(), d)
    })?)
    .into_iter()
    .collect())
}
#[cfg(test)]
pub(super) fn verify_isolated_exports(s: &str, expected: &BTreeSet<String>) -> Result<()> {
    let want = k::frame(expected);
    k::bytes(|d| k::at_world_verify(s.as_bytes(), &want, d)).map(drop)
}
pub(super) fn audit_archive_symbols(s: &str) -> Result<usize> {
    Ok(
        k::as_text(k::bytes(|d| k::at_world_symbols(s.as_bytes(), d))?)
            .parse()
            .unwrap(),
    )
}
#[cfg(test)]
pub(super) fn find_embedded_ranges(s: &[u8], blobs: &[Vec<u8>]) -> Vec<Range<usize>> {
    let b = k::frame(blobs);
    let data = k::bytes(|d| k::at_world_ranges(s, &b, d)).unwrap();
    let word = |w: &[u8]| u32::from_le_bytes(w.try_into().unwrap()) as usize;
    data.chunks_exact(8)
        .map(|v| word(&v[..4])..word(&v[4..]))
        .collect()
}
#[cfg(test)]
pub(super) fn audit_object_bytes(
    s: &[u8],
    excluded: &[Range<usize>],
    markers: &[&str],
) -> Result<()> {
    let ranges: Vec<u8> = excluded
        .iter()
        .flat_map(|p| [p.start as u32, p.end as u32])
        .flat_map(u32::to_le_bytes)
        .collect();
    let names = k::frame(markers);
    k::bytes(|d| k::at_world_audit(s, &ranges, &names, d)).map(drop)
}
#[cfg(test)]
pub(super) fn derive_world_dev_markers(dirs: &[PathBuf]) -> Vec<String> {
    use std::os::unix::ffi::OsStrExt;
    k::strings(&walk(k::frame(dirs.iter().map(|p| p.as_os_str().as_bytes()))).unwrap())
}
pub(super) fn walk(mut entries: Vec<u8>) -> Result<Vec<u8>> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let mut pending = vec![];
    let mut files = k::Storage::default();
    let mut job = [0u64; 17];
    job[0] = 1;
    let mut c = [0; 8];
    loop {
        let data = k::bytes(|d| k::at_world_walk(&mut job, &c, &pending, &entries, d)).unwrap();
        if job[11] == 0 {
            break;
        }
        c = [0; 8];
        c[..4].copy_from_slice(&job[9..13]);
        let a = job[14] as usize;
        let b = a + job[15] as usize;
        let path = PathBuf::from(std::ffi::OsString::from_vec(data[a..b].to_vec()));
        pending = data[b..].to_vec();
        entries.clear();
        match job[11] {
            12 => match fs::read_dir(path) {
                Ok(list) => {
                    for item in list.flatten() {
                        let p = item.path();
                        entries.push(p.is_dir() as u8);
                        entries.extend(k::frame([p.as_os_str().as_bytes()]));
                    }
                }
                Err(_) => c[5] = 1,
            },
            8 => match fs::read(path) {
                Ok(s) => files.capture(&s)?,
                Err(_) => c[5] = 1,
            },
            _ => unreachable!(),
        }
    }
    k::bytes(|d| k::at_world_markers(files.lend(), d))
}
#[cfg(test)]
#[path = "world_audit_tests.rs"]
mod tests;
